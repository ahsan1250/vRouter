# NAT44 Subsystem

> Document ID: VROUTER-SS-NAT-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

IPv4-to-IPv4 translation: basic NAT (1:1), NAPT (many-to-one with ports), static mappings, and the
subscriber-aware modes PBA, DET44, and NET44. NAT64 is covered in `IPV6.md`; CGNAT scale and policy are
covered in `CGNAT.md`.

Behavioral requirements: RFC 4787 (UDP), RFC 5382 (TCP), RFC 5508 (ICMP), RFC 6888 (CGN).

## 2. Modes

| Mode | Mapping | Port allocation | Logging model |
|---|---|---|---|
| Basic NAT | 1:1 inside to outside | All ports | Mapping events |
| NAPT | Many inside to one outside | Dynamic per flow | Per-flow or sampled |
| Static NAT | Configured 1:1 or subnet | Fixed | Config audit |
| PBA | Subscriber to block of outside ports | Block allocation | Per block, not per flow |
| DET44 | Deterministic tuple mapping | Derived port range | Per block/subscriber |
| NET44 | Network-specific static mapping | Fixed/range | Config audit |

Only one mode is active per NAT instance/VRF in v1.

## 3. Data structures

### 3.1 Binding

| Field | Type | Notes |
|---|---|---|
| binding_id | uint64 | Hash key |
| vrf_id | uint32 | Isolation |
| inside_addr | uint32 | Subscriber address |
| outside_addr | uint32 | Public/shared address |
| inside_port | uint16 | 0 for basic/static |
| outside_port | uint16 | Translated port |
| protocol | uint8 | TCP/UDP/ICMP/other |
| state | uint8 | active, closing, expired |
| last_seen | uint64 | Monotonic nanoseconds |
| flags | uint16 | static, pba, det44, hairpin |
| subscriber_id | uint64 | Back-reference for logging |

### 3.2 Session table

A per-worker hash table keyed by `(vrf_id, protocol, outside_addr, outside_port, remote_addr,
remote_port)` for downstream, and `(vrf_id, protocol, inside_addr, inside_port, remote_addr,
remote_port)` for upstream. Entries are cache-line aligned; target 1M entries per instance with 8-way
bucketization and RCU updates.

## 4. Packet processing

```mermaid
flowchart LR
  IN[Packet] --> ACL[ACL]
  ACL --> CLS[NAT classification]
  CLS --> LOOK[Session lookup]
  LOOK -->|hit| XLT[Translate]
  LOOK -->|miss| ALLOC[Allocate mapping/port]
  ALLOC --> XLT
  XLT --> QOS[QoS]
  QOS --> FIB[FIB]
```

Upstream:

1. Classify by subscriber policy and VRF.
2. Look up existing binding/session.
3. If miss, allocate outside address/port per mode.
4. Rewrite source address/port; update checksums incrementally.
5. Emit allocation event if the mode logs allocations.

Downstream:

1. Look up session by outside tuple.
2. Rewrite destination to inside address/port.
3. Apply subscriber QoS.
4. Forward to subscriber session.

Hairpinning: inside-to-inside traffic is translated and looped back within the same worker; the
packet is not sent to the NIC.

## 5. Port allocation

| Mode | Algorithm |
|---|---|
| NAPT | Per-outside-IP port bitmap; allocate lowest free port in the ephemeral range; randomize start to reduce prediction |
| PBA | Block allocator per outside IP; block size 512/1024/2048; per-subscriber affinity |
| DET44 | Hash inside tuple to a port range per RFC 7422 algorithm |
| Static | Configured mapping; no dynamic allocation |

Port ranges exclude well-known ports (0-1023) and configurable reserved ranges. Allocation is
per-outside-IP sharded to avoid a global lock. Exhaustion triggers `nat.exhausted` and a defined drop
policy.

## 6. Timeouts

| Protocol | Default | Configurable range |
|---|---:|---|
| TCP established | 7440 s | 60-86400 |
| TCP transitory | 240 s | 30-3600 |
| UDP | 300 s | 30-86400 |
| ICMP | 60 s | 10-600 |
| Other | 120 s | 30-3600 |

Timeouts are per binding; a per-worker timer wheel expires entries in batches. Expiry frees the port
and emits a release event where the logging model requires it.

## 7. Checksum handling

- Incremental update for IPv4 header checksum and TCP/UDP checksum.
- ICMP echo identifiers are translated; ICMP error payloads are translated with the embedded packet.
- Fragments: the first fragment carries L4 ports; subsequent fragments use a fragment table keyed by
  IP ID. Reassembly is not required for NAT44 but fragment state is bounded.
- Hardware TX checksum offload is used after software rewrite where the NIC supports it.

## 8. Concurrency and memory

- Per-worker session tables; no cross-worker sharing in the fast path.
- Control-plane changes use RCU: new entries published atomically, old entries freed after a grace
  period.
- Per-entry memory target: 128-192 bytes; 1M entries ~128-192 MB.
- Port bitmaps: 64 KB per outside IP for 524K ports (one bit per port), shared read-mostly.
- Allocation and expiry counters are per-worker and aggregated every 100 ms.

## 9. Logging

- Basic/NAPT: per-flow creation and deletion can be sampled; full logging is configurable but expensive.
- PBA/DET44: log block allocation/release and subscriber binding, not every flow.
- All events carry the fields in `../07-compliance/CGNAT_LOGGING.md`.
- Logging is asynchronous; the dataplane writes to a bounded ring consumed by `vrouter-log`.

## 10. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `NatService.CreateNatInstance` | gRPC | Config commit |
| `NatService.GetBindings` | gRPC | Paginated, filterable |
| `NatService.GetPoolUtilization` | gRPC | Per pool/outside IP |
| `NatService.AddStaticMapping` | gRPC | Audited |
| `nat.mapping.created/released` | Event | Compliance |
| `nat.exhausted` | Event | Alarm |
| `DataplaneService.InstallNat` | gRPC | DPI |

## 11. Failure handling

| Failure | Behavior |
|---|---|
| Pool exhausted | Drop new flows, alarm, existing flows continue |
| Port exhausted | Drop new flows, alarm, optional port reclaim |
| Table full | Drop new sessions, alarm, keep existing |
| Worker restart | Entries on that worker lost; flows re-establish; alarm |
| Control-plane restart | Reconcile static mappings; dynamic state rebuilt from checkpoint if enabled |
| Log pipeline down | Ring fills, drop-oldest, loss counter, alarm |
| Checksum error | Drop, count, no translation |

## 12. Related documents

- `CGNAT.md`, `PBA.md`, `DET44.md`, `NET44.md`
- `../07-compliance/CGNAT_LOGGING.md`
- `../10-decisions/ADR-0009.md`
