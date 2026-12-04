# Control Plane Architecture

> Document ID: VROUTER-AR-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Design goals

The complete vRouter control plane is written in Rust. There are no C/C++ control-plane services. Hardware inventory normalization, matrix verification and qualification status are Rust-owned; a narrow read-only C plugin inside VPP exposes DPDK ethdev facts only. This applies to every service listed in this document, the API gateway, CLI, hardware-probe orchestration and dp-agent. It must:

- own all authoritative state and survive dataplane restarts;
- serialize state changes through a single writer per object;
- keep the forwarding path independent of control-plane availability;
- provide typed, versioned contracts to the API and dataplane;
- recover by reconciliation rather than by replaying ad-hoc commands.

## 2. Rust implementation rule

All control-plane business logic, state machines, protocol control, management endpoints and orchestration are Rust. Rust crates may use audited native dependencies through narrow FFI only where unavoidable; such dependencies do not move packet processing into the control plane. C/C++ packet processing remains exclusively in vrouter-dp/VPP dataplane plugins.

## 3. Service decomposition

| Service | Process | Owns | Key APIs | Emits |
|---|---|---|---|---|
| Config Manager | `vrouter-config` | Candidate/running/startup config, commit journal, audit | `ConfigService` | `config.committed`, `config.rollback` |
| Routing Manager | `vrouter-routing` | RIB, route policy, VRF, FIB shadow | `RoutingService` | `routing.route.changed`, `routing.converged` |
| BGP Service | `vrouter-routing` | BGP peers, sessions, Adj-RIB-In/Out, policy | `RoutingService` | `routing.bgp.peer.*` |
| OSPF Service | `vrouter-routing` | Areas, adjacencies, LSDB, SPF | `RoutingService` | `routing.ospf.*` |
| IS-IS Service | `vrouter-routing` | Levels, adjacencies, LSDB, SPF | `RoutingService` | `routing.isis.*` |
| BFD Service | `vrouter-routing` | BFD sessions and timers | `RoutingService` | `routing.bfd.*` |
| VRF Manager | `vrouter-routing` | VRF definitions and route leaking policy | `RoutingService` | `routing.vrf.*` |
| Interface Manager | `vrouter-routing` | L2/L3 interface config, VLAN, QinQ, MTU | `InterfaceService` | `interface.state.changed` |
| Subscriber Manager | `vrouter-subscriber` | Session state, identity, policy binding | `SubscriberService` | `subscriber.session.*` |
| PPPoE Manager | `vrouter-subscriber` | PPPoE discovery and PPP FSM | `SubscriberService` | `subscriber.pppoe.*` |
| IPoE Manager | `vrouter-subscriber` | DHCPv4/DHCPv6/PD leases | `SubscriberService` | `subscriber.ipoe.*` |
| RADIUS Client | `vrouter-subscriber` | RADIUS transactions, CoA/DM, accounting | `SubscriberService` | `aaa.radius.*` |
| DHCP Manager | `vrouter-subscriber` | DHCP relay/server behavior | `SubscriberService` | `subscriber.dhcp.*` |
| Pool Manager | `vrouter-subscriber` | IPv4/IPv6/PD pools and leases | `SubscriberService` | `subscriber.pool.*` |
| NAT Manager | `vrouter-policy` | NAT44 pools, mappings, timeouts | `NatService` | `nat.mapping.*` |
| CGNAT Manager | `vrouter-policy` | CGNAT policy, PBA, DET44 | `NatService` | `nat.block.*`, `nat.exhausted` |
| QoS Manager | `vrouter-policy` | Policy objects, hierarchy, attachment | `QosService` | `qos.policy.*` |
| ACL Manager | `vrouter-policy` | ACL objects and attachment | `AclService` | `acl.policy.*` |
| Event Manager | `vrouter-telemetry` | Event bus fan-out, subscriptions | `EventService` | All domain events |
| Telemetry Manager | `vrouter-telemetry` | Counters, histograms, alarms, SNMP | `TelemetryService` | `telemetry.*` |
| System Health Manager | `vrouter-telemetry` | Health gates, watchdog, resource alarms | `SystemService` | `system.health.*` |
| Hardware Inventory Manager | `vrouter-hwprobe` | Host/PCI/NUMA inventory, signed support matrix, DPDK/VPP runtime capability join and hardware snapshot | `SystemService.GetHardware` | `system.hardware.inventory.*` |
| Compliance Logger | `vrouter-log` | Session/NAT logs, lookup index, integrity | `AuditService` | `compliance.record.*` |

## 4. Concurrency model

| Workload | Model | Rationale |
|---|---|---|
| API request handling | Tokio multi-threaded runtime | I/O-bound, high fan-out |
| RADIUS/DHCP transactions | Tokio tasks with bounded semaphores | Network I/O with strict timeouts |
| Config validation | Tokio tasks plus CPU pool | Schema and cross-service checks |
| RIB computation and SPF | Dedicated OS threads | CPU-bound, predictable latency |
| FIB diffing and programming | Single writer thread per VRF | Ordering and transactional batching |
| Session state | Sharded single-writer (64 shards) | Avoid global locks at 100K sessions |
| Timers | Hierarchical timing wheel per shard | O(1) insert/cancel, bounded memory |
| Event publication | Bounded MPSC to event manager | Backpressure and loss accounting |
| Telemetry aggregation | Per-core counters read by one aggregator | No atomics in fast path |

Rules:

- No `async` in a function that holds a state write lock.
- No blocking syscall in a Tokio task; use `spawn_blocking` only at the boundary.
- Bounded channels everywhere. Unbounded queues are prohibited in the control plane.
- `parking_lot` mutexes for short critical sections; `arc-swap` for read-mostly snapshots.
- Cross-service calls use deadlines; retries only for idempotent operations.

## 5. State machine and lifecycle

```mermaid
stateDiagram-v2
  [*] --> Starting
  Starting --> LoadingConfig: schema loaded
  LoadingConfig --> Reconciling: config valid
  LoadingConfig --> Failed: invalid startup config
  Reconciling --> Ready: generation match
  Ready --> Degraded: dependency unavailable
  Degraded --> Ready: dependency restored
  Ready --> Draining: shutdown or upgrade
  Draining --> Stopped: state checkpointed
  Failed --> Starting: operator retry
  Stopped --> [*]
```

Lifecycle rules:

- `Starting` to `Ready` requires all declared dependencies healthy or explicitly optional.
- `Degraded` keeps serving read APIs and forwarding; write APIs return `VR-SYS-1031` until recovered.
- `Draining` stops accepting new work, finishes in-flight transactions, checkpoints state, then exits.
- A service that exceeds its restart budget enters `Failed` and raises a critical alarm.

## 6. Configuration ownership and validation

The Config Manager is the only writer of configuration. Each manager registers a schema fragment and
a validator. Validation has three levels:

1. **Schema validation** - types, ranges, required fields, referential integrity.
2. **Semantic validation** - cross-object rules (for example, a QoS policy referenced by a subscriber
   profile must exist; a NAT pool must not overlap a subscriber pool).
3. **Dataplane dry-run** - `dp-agent` validates that the requested objects can be represented in VPP
   (table sizes, queue counts, memory).

A commit fails if any level fails. The error includes the object path and error registry code.

## 7. Event model

Events are immutable protobuf messages with:

- `event_id` (UUIDv7), `occurred_at` (UTC), `source_service`, `generation`;
- `subject` (typed reference), `severity`, `correlation_id`, `causation_id`;
- `payload` (typed oneof).

Delivery semantics:

- Control-plane events: at-most-once over gRPC streams, with a periodic snapshot for recovery.
- Compliance/accounting events: at-least-once through the broker abstraction, deduplicated by `event_id`.
- Consumers must be idempotent. Event order is guaranteed per subject, not globally.

## 8. Timer and session scale

At 100K sessions the control plane maintains:

- session records with monotonic deadlines;
- accounting interim timers (default 300 s, configurable);
- idle timers;
- RADIUS retransmission timers;
- CoA/Disconnect transaction timers.

Design: 64 shards, each with a hashed timing wheel of 1-second granularity and a 60-minute horizon.
Worst-case timer operations are O(1); expiry processing is batched per shard. Timer state is
checkpointed every 30 s and on graceful shutdown.

## 9. Failure behavior by service

| Service failure | Forwarding impact | Recovery |
|---|---|---|
| Config Manager | None | Restart, reload running config from DB, resume commit journal |
| Routing Manager | None (FIB remains) | Restart, replay config, re-establish protocols, reconcile FIB |
| Subscriber Manager | Existing sessions forward; new sessions fail | Restart, load checkpoint, reconcile dataplane, resume RADIUS |
| Policy Manager | Existing NAT/QoS/ACL remains | Restart, reload policy, reconcile VPP |
| Telemetry | None | Restart, counters resync from VPP stats |
| Log collector | None; logs spool | Restart, drain spool, deduplicate |
| API gateway | None | Restart, clients retry |
| Dataplane | Total forwarding outage | Restart VPP, restore ports, full reconciliation |

## 10. Observability of the control plane

Every service exposes:

- `GET /healthz` and `GET /readyz` on its UDS;
- Prometheus metrics: request rate, error rate, latency histogram, queue depth, state counts;
- structured logs with `trace_id`, `span_id`, `service`, `generation`;
- OpenTelemetry traces for cross-service calls (sampled, never in the packet path).

## 11. Related documents

- `LANGUAGE_ALLOCATION.md`
- `../03-interfaces/SERVICE_CONTRACTS.md`
- `../03-interfaces/INTERNAL_APIS.md`
- `../03-interfaces/EVENT_CATALOG.md`
- `../02-subsystems/ROUTING.md`, `../02-subsystems/PPPOE.md`, `../02-subsystems/NAT44.md`
- `../10-decisions/ADR-0002.md`, `ADR-0004.md`, `ADR-0007.md`


## RADIUS group resolver

`vrouter-subscriber` owns the Rust RADIUS Group Resolver and the versioned group configuration. It evaluates the trusted access attachment and parsed 802.1Q/QinQ tag stack, validates that exactly one named group matches, then dispatches authentication to that group's auth IP/port. The session stores the selected group/config generation; all accounting events use the pinned group's accounting IP/port. Group configuration changes affect new sessions unless an explicit, audited session migration is designed later.

Each named group directly contains endpoint configuration and VLAN matches; there is no extra domain-to-server-group indirection in the initial model. QoS/HQoS remains a global shared registry keyed by Filter-Id.
