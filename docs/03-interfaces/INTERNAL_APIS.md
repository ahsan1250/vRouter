# Internal APIs

> Document ID: VROUTER-IF-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 2 | Last updated: 2026-12-03

## 1. Transport

- gRPC over Unix domain sockets under `/run/vrouter/`.
- Protobuf messages in `protobuf/`.
- Deadlines on every call; no unbounded waits.
- Peer credentials checked (UID/GID) in addition to socket permissions.
- Optional mTLS for cross-host management services in future.

## 2. Dataplane Programming Interface (DPI)

```mermaid
sequenceDiagram
  participant M as Manager
  participant A as dp-agent
  participant V as VPP
  M->>A: Stage(txn_id, generation, objects)
  A->>A: validate, encode, store rollback token
  A-->>M: StageResult(staged_ids)
  M->>A: Apply(txn_id)
  A->>V: batch begin + messages + batch end
  V-->>A: results
  A-->>M: ApplyResult(applied_ids, errors)
  Note over M,A: On error: Abort(txn_id) or automatic compensation
```

### Methods

| Method | Request | Response | Idempotent | Timeout |
|---|---|---|---|---|
| `Stage` | txn_id, generation, repeated Object | staged_ids, errors | Yes (same txn) | 10 s |
| `Apply` | txn_id | applied_ids, errors | Yes | 30 s |
| `Abort` | txn_id | ok | Yes | 5 s |
| `Reconcile` | generation, scope | diff, applied | Yes | 60 s |
| `Dump` | scope | objects | Yes | 30 s |

### Object types

`Interface`, `Route`, `Session`, `NatBinding`, `PbaBlock`, `Det44Binding`, `QosHierarchy`, `Acl`, `Vrf`, `PuntRule`.

Every object has:

```text
object_id      string
object_type    enum
generation     uint64
version        uint64
op             create | update | delete
payload        oneof
```

Rules:

- A stale generation is rejected with `VR-DP-1301`.
- `Stage` validates representability (table capacity, queue count, memory) before `Apply`.
- `Apply` is atomic per transaction; partial application triggers compensation.
- `Reconcile` compares desired state with VPP dump and repairs drift.
- No manager has a VPP socket; only `dp-agent` does.

## 3. Config service internal contract

| Method | Request | Response | Notes |
|---|---|---|---|
| `Validate` | candidate diff, generation | per-service errors | Dry-run, no side effects |
| `Prepare` | txn_id, diff | staged handles | Managers reserve resources |
| `Commit` | txn_id | applied generation | All-or-nothing |
| `Abort` | txn_id | ok | Release staged resources |
| `GetGeneration` | none | running generation | Used by health |

Managers must implement `Validate`, `Prepare`, `Commit`, `Abort` and be idempotent per `txn_id`.

## 4. Subscriber to dataplane

| Method | Request | Response | Notes |
|---|---|---|---|
| `InstallSession` | session entry, generation | ok | Creates upstream/downstream entries |
| `RemoveSession` | session_id, generation | ok | RCU unlink, deferred free |
| `UpdateSessionPolicy` | session_id, qos_handle, acl_handle, generation | ok | Atomic swap |
| `RestoreSessions` | repeated entries | count | Startup reconciliation |
| `GetSessionStats` | session_id | counters | On-demand |

## 5. Routing to dataplane

| Method | Request | Response | Notes |
|---|---|---|---|
| `InstallRoute` | vrf, prefix, next_hops, generation | ok | Batched |
| `RemoveRoute` | vrf, prefix, generation | ok | Batched |
| `InstallAdjacency` | adjacency | ok | Before route referencing it |
| `InstallVrf` | vrf | ok | Table creation |
| `GetFib` | vrf, afi | entries | Reconciliation |

## 6. Policy to dataplane

| Method | Request | Response | Notes |
|---|---|---|---|
| `InstallNat` | nat instance/pool/binding | ok | Mode-specific |
| `InstallPbaBlock` | block | ok | Includes port range |
| `InstallDet44Binding` | binding | ok | Deterministic range |
| `InstallQosHierarchy` | hierarchy | handle | Shadow + swap |
| `InstallAcl` | acl | handle | Attach to interface/VRF |
| `RemovePolicy` | handle, generation | ok | Refcounted |

## 7. Event service contract

| Method | Request | Response | Notes |
|---|---|---|---|
| `Publish` | event | ack | At-most-once stream |
| `Subscribe` | filter, resume_token | stream | Reconnect with token |
| `GetSnapshot` | subject | state | Recovery |

Events are described in `EVENT_CATALOG.md`.

## 8. Error model

Internal errors use the same registry as external errors, with a `retryable` flag and a `details` map.
The DPI returns per-object errors so a manager can report the exact failing object.

## 9. Related documents

- `SERVICE_CONTRACTS.md`, `EVENT_CATALOG.md`
- `protobuf/dataplane.proto`, `protobuf/config.proto`
- `../01-architecture/DATAPLANE_ARCHITECTURE.md`


## RADIUS group resolver internal contract (proposed)

| Operation | Input | Result |
|---|---|---|
| `ResolveRadiusGroup` | access attachment, tag depth, outer VLAN, inner VLAN, config generation | exactly one group ID/name or typed no-match/ambiguous error |
| `GetRadiusGroup` | group ID/name, generation | auth endpoint, accounting endpoint, security references, timers |
| `PinRadiusGroupToSession` | session ID, group ID, config generation, selected endpoint identity | durable session association |
| `GetPinnedAccountingEndpoint` | session ID | original group's accounting endpoint for Start/Interim/Stop |

These are Rust control-plane operations. No RADIUS lookup, VLAN matching or database call is permitted in the packet fast path.


## 10. RADIUS group management service

The named-group management contract is exposed by `RadiusGroupService` in
`protobuf/aaa.proto`, hosted inside the Rust `vrouter-subscriber` process. Its methods are
`List`, `Get`, `Create`, `Update`, `Delete` and `TestEndpoint`.

- Create/update/delete operate on candidate configuration and carry generation checks where applicable.
- The resolver validates attachment-scoped 802.1Q and QinQ selectors globally; ambiguous overlaps
  reject validation/commit rather than selecting an arbitrary group.
- Group selection occurs before Access-Request using trusted ingress metadata.
- A successful session pins group ID/name, configuration generation and selected endpoint identity.
  Accounting Start/Interim/Stop uses the pinned accounting endpoint even after later config changes.
- Endpoint tests are diagnostics only; they do not authenticate subscribers.
- The API exposes secret-manager references or TLS profile references, never secret material.
- No RADIUS transaction, VLAN group selection, DB lookup or secret resolution runs in the packet fast path.


## 11. Hardware inventory contract

`vrouter-hwprobe` is the Rust owner of hardware discovery, exact support-matrix verification and
the normalized snapshot. The system gRPC contract is `SystemService.GetHardware(Empty) -> Hardware`
and is defined in `protobuf/system.proto`. REST `GET /system/hardware` returns the same
`HardwareCapabilities` projection. The API gateway does not recalculate device support status.

Discovery uses two phases:

1. Host preflight reads PCI/sysfs, CPU/NUMA, driver, firmware and PCIe data before VPP may claim
   forwarding devices.
2. Runtime phase queries the VPP `vrouter-hwcap` plugin over the VPP binary API. The plugin is a
   read-only C module using DPDK ethdev information; it does not configure queues, offloads, link,
   FEC or binding.

The VPP plugin API is defined in VPP's native versioned `.api` message format, not in protobuf.
The Rust service joins host and DPDK data by PCI BDF and physical-port identity, validates the signed
release matrix, writes the atomic snapshot and returns final support status. The `Hardware` message
contains schema/probe versions, generation, support-matrix digest/signature result typed platform identity, CPU sockets/core/SMT and NUMA topology, memory/hugepage and storage data,
and per-adapter and per-port capability data.

`vrouter-hwprobe` must not initialize a second DPDK EAL against VPP-owned NICs. The probe is
read-only; rescan is privileged, audited and rate-limited. Candidate, unvalidated or unsupported
devices are not admitted to production forwarding.

