# Language Allocation and Implementation Boundaries

> Document ID: VROUTER-AR-008 | Version: 0.1.0-draft | Status: Owner-confirmed language direction; detailed module design pending
> Phase: Architecture baseline | Last updated: 2026-12-04

## 1. Normative language decision

The vRouter implementation has a strict two-language split for its core networking architecture:

- **Control plane: 100% Rust.**
- **Dataplane: C/C++.**

This is a project-level architecture rule. No control-plane subsystem is to be implemented in C/C++, and no packet-forwarding dataplane stage is to be implemented in Rust.

## 2. Control plane — Rust only

All vRouter control-plane processes, services, state machines and management backends are Rust components.

| Component / responsibility | Language | Scope |
|---|---|---|
| Configuration manager | Rust | Candidate/running/startup config, validation, commit, rollback, audit |
| Routing control | Rust | BGP, OSPFv2/v3, IS-IS, BFD, RIB, route policy, VRF, FIB computation |
| Dataplane agent (`dp-agent`) | Rust | VPP binary API client, transactional programming, idempotency, reconciliation |
| Subscriber/session manager | Rust | PPPoE/PPP FSM control, IPoE session lifecycle, subscriber identity and state |
| AAA / RADIUS | Rust | Authentication, authorization, accounting, CoA and Disconnect |
| DHCP / address management | Rust | DHCPv4/v6 control, Prefix Delegation, pools and leases |
| Policy managers | Rust | NAT/CGNAT/PBA/DET44 configuration and state ownership, QoS/HQoS policy objects, ACL policy |
| Telemetry and health | Rust | Counter aggregation, alarms, SNMP agent, health/readiness |
| Compliance/event logging | Rust | Event collection, durable spool orchestration, export, audit integrity |
| API gateway | Rust | REST/OpenAPI, gRPC, WebSocket, authentication, RBAC, rate limiting |
| CLI | Rust | Local/remote operator CLI and command processing |
| Hardware orchestration / `vrouter-hwprobe` | Rust | Read-only host inventory, support-matrix verification, VPP runtime API client, qualification decision and hwcaps publication |

The Rust control plane owns authoritative configuration and service state. It computes desired forwarding state and programs it through `dp-agent`; it does not forward subscriber packets.

## 3. Dataplane — C/C++ only

All packet-path processing is implemented in C/C++ within VPP/DPDK and vRouter dataplane plugins.

| Component / responsibility | Language | Scope |
|---|---|---|
| VPP core and graph runtime | C | Base packet graph, buffer lifecycle, worker scheduling, VPP APIs |
| DPDK integration / PMD interaction | C (VPP/DPDK native) | NIC queues, descriptors, DMA, RSS, poll-mode I/O |
| Access parsing and decapsulation | C/C++ | Ethernet, VLAN, QinQ, PPPoE/IPoE packet classification |
| Subscriber fast-path lookup | C/C++ | Session-key lookup, subscriber context and policy-handle lookup |
| Routing/forwarding nodes | C (VPP native) / C/C++ (custom nodes) | FIB lookup integration, adjacency, rewrite, forwarding |
| NAT44 / CGNAT / PBA / DET44 datapath | C/C++ | Translation, mapping lookup, port-block handling |
| ACL and packet security fast path | C/C++ | Stateless ACL match, anti-spoof and packet-stage enforcement |
| QoS / HQoS | C/C++ | Classification, policing, shaping, queue scheduling and counters |
| Packet metadata and counters | C/C++ | Fixed-layout metadata, per-worker state and batched counters |
| Logging export hooks | C/C++ | Non-blocking event/flow record generation to bounded rings |
| Hardware capability query plugin (`vrouter-hwcap`) | C (VPP plugin; not a packet graph node) | Read-only DPDK ethdev device/link/queue/offload query exposed through versioned VPP binary API |

C is the native integration baseline because VPP and DPDK expose C APIs and plugin interfaces. C++ may be used for selected dataplane modules where justified, but it must remain behind a stable C-compatible boundary. C++ exceptions, RTTI-dependent ownership and C++ object lifetimes must not cross the VPP C ABI.

## 4. Control-plane / dataplane boundary

1. Rust services compute desired state and validate business/configuration policy.
2. Rust `dp-agent` converts typed, versioned requests into VPP binary API operations.
3. VPP applies dataplane objects and reports operation status.
4. Rust managers reconcile observed dataplane state against authoritative control-plane state.
5. The packet fast path executes entirely inside VPP/C/C++ dataplane code.

Allowed communication includes versioned gRPC/protobuf over Unix domain sockets between Rust services, the Rust `dp-agent`, VPP binary API, and read-only/async VPP stats interfaces.

Prohibited patterns:

- Rust callbacks or FFI calls from a packet-processing node into a control-plane service.
- Synchronous database, RADIUS, DNS, logging or management API calls from the packet path.
- C/C++ control-plane daemons that own business state or duplicate Rust service ownership.
- Rust packet hooks in the VPP fast path.
- Per-packet cross-process RPC or control-plane lookups.

## 5. Languages outside the core CP/DP split

| Language | Permitted use | Not permitted to replace |
|---|---|---|
| TypeScript / React | Web management UI | Rust API/control services or C/C++ dataplane |
| SQL | Database schema, migrations and queries | Control-plane business logic |
| Shell | Build, packaging, service lifecycle and lab scripts | Core CP/DP services |
| Python | Test harnesses, traffic/lab automation, code generation and analysis | Production packet path or authoritative CP services |
| Protocol Buffers | Language-neutral interface definitions; generated Rust/C clients | Runtime implementation language |

Third-party systems such as PostgreSQL, ClickHouse, VictoriaMetrics and VPP retain their own upstream implementation languages; this does not alter the vRouter component allocation.

## 6. Build, ABI and quality gates

- Pin Rust toolchain and crate dependencies; enforce formatting, Clippy, tests, dependency audit and reproducible builds.
- Pin VPP, DPDK, compiler, SDK, kernel and NIC-driver support combinations.
- Build C/C++ plugins against the exact supported VPP plugin ABI; run static analysis, sanitizers where compatible, ABI checks and dataplane regression tests.
- Keep protobuf/OpenAPI contracts language-neutral and versioned.
- Do not permit direct shared mutable state between Rust control-plane processes and C/C++ dataplane workers. Use explicit API messages, generation IDs and documented shared-memory/statistics contracts.
- Benchmark C/C++ packet processing independently and end-to-end; language choice alone is not evidence of throughput or CPU efficiency.

## 7. Related documents

- `SYSTEM_ARCHITECTURE.md`
- `CONTROL_PLANE_ARCHITECTURE.md`
- `DATAPLANE_ARCHITECTURE.md`
- `PROCESS_ARCHITECTURE.md`
- `../04-dataplane/PACKET_PIPELINE.md`
- `../11-implementation/IMPLEMENTATION_BLUEPRINT.md`
