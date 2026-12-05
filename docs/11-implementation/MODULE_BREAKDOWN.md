# Module Breakdown

> Document ID: VROUTER-IM-002 | Version: 0.2.0 | Status: Draft for review; P0 skeleton status added
> Phase: 3 | Last updated: 2026-12-05

LOC values are rough planning estimates, not commitments. Owners are roles, not named people.

## 1. Control-plane crates

| Module | Responsibility | Depends on | Est. LOC | Owner |
|---|---|---|---:|---|
| `vrouter-common` | IDs, errors, time, config types, tracing | - | 6,000 | Platform |
| `vrouter-config` | Candidate/running/startup, validate, commit, rollback | common, dp | 10,000 | Config |
| `vrouter-routing` | RIB, FIB shadow, VRF, policy, redistribution | common, dp | 14,000 | Routing |
| `vrouter-bgp` | BGP FSM, attributes, policy, GR | routing | 18,000 | Routing |
| `vrouter-ospf` | OSPFv2/v3, LSDB, SPF | routing | 12,000 | Routing |
| `vrouter-isis` | IS-IS L1/L2, SPF | routing | 10,000 | Routing |
| `vrouter-bfd` | BFD v1, echo, timers | routing | 3,000 | Routing |
| `vrouter-subscriber` | Session manager, pools, timers, checkpoint | common, dp, radius | 16,000 | Subscriber |
| `vrouter-pppoe` | PPPoE discovery, PPP FSM, LCP/auth/IPCP | subscriber | 9,000 | Subscriber |
| `vrouter-ipoe` | IPoE, DHCPv4/v6 client, PD | subscriber | 8,000 | Subscriber |
| `vrouter-radius` | RADIUS auth/accounting/CoA/DM, failover | common | 7,000 | AAA |
| `vrouter-policy` | NAT/QoS/ACL models, validation, install | common, dp | 12,000 | Policy |
| `vrouter-dp` | VPP API client, stage/apply/abort, reconcile | common | 10,000 | Dataplane |
| `vrouter-telemetry` | Counter cache, SNMP, health, alarms | common, dp | 9,000 | Observability |
| `vrouter-log` | Ring drain, normalize, broker abstraction, ClickHouse, chain | common | 10,000 | Compliance |
| `vrouter-api` | REST/OpenAPI, gRPC, WebSocket, OIDC, RBAC | all | 12,000 | Management |
| `vrouter-cli` | Parser, registry, modes, renderer | api | 8,000 | Management |
| `vrouter-hwprobe` | Rust read-only CPU/NUMA/PCI/NIC discovery, optional ethtool/devlink identity collectors, exact support-matrix matching with expiry/replay/digest protection, versioned hwcaps snapshots and `probe` CLI | common; phase-B VPP API trait boundary | 3,000 | Platform |

### Hardware capability plugin (C; VPP process, not packet path)

| Module | Responsibility | Owner |
|---|---|---|
| `vrouter-hwcap` | Read-only DPDK ethdev/device-info/link/queue/offload queries exposed through a versioned VPP binary API; no packet graph node and no device configuration | Dataplane/Platform |

The plugin must not perform filesystem, support-matrix or policy work. Rust remains the only owner of
inventory normalization, qualification status, snapshot publication and startup enforcement.

## 2. Dataplane plugins (C)

| Module | Responsibility | Est. LOC | Owner |
|---|---|---:|---|
| `bng-input` | Access decap, session classify, punt rules | 4,000 | Dataplane |
| `bng-subscriber` | Session tables, feature bitmaps, counters | 6,000 | Dataplane |
| `bng-pba` | Block/port allocation, logging records | 5,000 | Dataplane |
| `bng-hqos` | 3-level scheduler, token buckets, DRR | 9,000 | Dataplane |
| `bng-output` | Rewrite, encap, counters | 3,000 | Dataplane |

## 3. Frontend and packaging

| Module | Responsibility | Est. LOC | Owner |
|---|---|---:|---|
| `web` | React UI, charts, config diff, compliance UI | 25,000 | Frontend |
| `deploy` | systemd units, A/B upgrade, packaging | 3,000 | Platform |
| `tests` | Lab harness, traffic, protocol simulators | 15,000 | QA |

## 4. Total estimate

| Area | LOC |
|---|---:|
| Rust control plane | ~184,000 |
| C plugins | ~27,000 |
| Frontend | ~25,000 |
| Tests/tools | ~15,000 |
| **Total** | **~251,000** |

This excludes generated code and vendored dependencies.

## 5. Dependency rules

- `common` depends on no service crate.
- Protocol crates depend on `routing`, not vice versa.
- `api` depends on service clients, never on their internals.
- `dp` is the only crate that links the VPP API.
- `log` and `telemetry` are consumers, never in the forwarding path.
- No circular crate dependencies; enforced in CI.

## 6. P0 workspace status (2026-12-05)

The workspace has 19 members. Only the P0 crates below contain behavior; the rest are compileable
stubs that establish the dependency graph.

| Crate | P0 state | Evidence |
|---|---|---|
| `vrouter-common` | Implemented | Registered error constants, IDs, time, tracing; unit tests |
| `vrouter-proto` | Implemented | `build.rs` compiles 14 canonical protobuf files; generated-type tests |
| `vrouter-dp` | Implemented boundary | `DataplaneClient` dry-run/stage/apply/abort and in-memory fake |
| `vrouter-config` | Implemented boundary | Commit/rollback, generation, compensation and storage trait; 8 integration tests |
| `vrouter-hwprobe` | Phase A implemented | Sysfs/procfs plus opt-in rtnetlink inventory, optional ethtool/devlink collectors, signed matrix with sequence/expiry/replay/digest and duplicate-identity checks, atomic sequence state, schema validation, atomic snapshot, `probe` CLI and fail-closed admission; 40 tests |
| Routing, BGP, OSPF, IS-IS, BFD, subscriber, PPPoE, IPoE, RADIUS, policy, telemetry, log, API, CLI | Stubs | Compile and crate-graph tests only |

Not implemented in P0: VPP `vrouter-hwcap`, pre/post BDF join, systemd ordering,
boot-to-first-packet and any forwarding dataplane. Optional ethtool/devlink identity collectors are
implemented; structured netlink remains preferred. See `AGENTS.md` next work.

## 7. Related documents

- `IMPLEMENTATION_BLUEPRINT.md`, `IMPLEMENTATION_ROADMAP.md`
- `../01-architecture/DEPENDENCY_MAP.md`
