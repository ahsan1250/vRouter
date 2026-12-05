# Traceability Matrix

> Document ID: VROUTER-IM-005 | Version: 0.3.1 | Status: Draft for review; P0 foundation and hwprobe hardening evidence added
> Phase: 4 | Last updated: 2026-12-05

Every requirement maps to design, contract, test, and evidence. A requirement without a test is not
implementable; a test without a requirement is either a regression test or scope creep.

## 1. Functional requirements

| Requirement | Design | Contract | Test | Evidence |
|---|---|---|---|---|
| FR-001 | 01/DATAPLANE, 05/PERF | - | TS-004, B-01..B-04 | Benchmark record |
| FR-002 | 02/PPPOE, 04/PIPELINE | CLI, REST | TS-003 S-02 | PCAP + counters |
| FR-003 | 04/PIPELINE | CLI | TS-002 | 9000 B test |
| FR-004 | 04/RX_TX | - | TS-004 | Queue counters |
| FR-005 | 01/PROCESS, 04/MEMORY | DPI | TS-005 F-09 | Recovery log |
| FR-006 | 04/PIPELINE | Telemetry | TS-003 S-01 | Counter dump |
| FR-007 | 02/PPPOE, 02/IPOE | REST | TS-003 S-16 | Soak report | 
| FR-008 | 01/HARDWARE_ABSTRACTION, NIC_QUALIFICATION_MATRIX, HWPROBE_IMPLEMENTATION_SPEC, 05/BENCHMARK | OpenAPI HardwareCapabilities/NicCapability/NicPortCapability/CpuTopology/MemoryTopology; gRPC SystemService.GetHardware; hwcaps-v1.schema.json | NIC-Q-001..014; hwprobe unit/integration suite | Exact PCI/SKU/software/host tuple evidence + approved qualification record |
| FR-101 | 02/ROUTING | Routing API | TS-003 S-06 | Route dump |
| FR-102 | 02/BGP | Routing API | TS-002, S-06 | Peer/prefix dump |
| FR-103 | 02/OSPF | Routing API | TS-002, S-06 | LSDB dump |
| FR-104 | 02/ISIS | Routing API | TS-002, S-06 | LSDB dump |
| FR-105 | 02/ROUTING | Routing API | TS-005 F-10 | BFD timeline |
| FR-106 | 02/ROUTING | Routing API | TS-003 S-06 | ECMP hash |
| FR-107 | 02/VRF | Routing API | TS-003 S-06 | VRF isolation |
| FR-108 | 02/ROUTING | Config API | TS-002 | Policy tests |
| FR-109 | 02/BGP | Routing API | TS-005 F-02 | GR test |
| FR-110 | 05/PERF | - | TS-004 | Convergence record |
| FR-201 | 02/PPPOE | Subscriber API (`GET /subscribers/sessions`, `api.subscriber.listSessions`) | TS-002, S-02 | FSM trace + session list |
| FR-202 | 02/PPPOE | Subscriber API | TS-002 | Auth matrix |
| FR-203 | 02/RADIUS | Subscriber API | TS-002 | RADIUS trace |
| FR-204 | 02/RADIUS | Subscriber API | TS-003 S-05 | CoA test |
| FR-205 | 02/IPOE, 02/DHCP | Subscriber API (`GET /subscribers/sessions`, `api.subscriber.listSessions`) | TS-002, S-03 | Lease dump + session list |
| FR-206 | 02/IPOE | Subscriber API | TS-003 S-03 | Pool test |
| FR-207 | 02/PPPOE | Subscriber API | TS-003 S-02 | Duplicate test |
| FR-208 | 02/QOS | QoS API | TS-003 S-09 | Policy dump |
| FR-209 | 02/PPPOE | Subscriber API | TS-003 S-02 | Timer test |
| FR-210 | 01/PROCESS | DPI | TS-005 F-03 | Recovery log |
| FR-211 | 05/MEMORY | - | TS-004 | Memory record |
| FR-301 | 02/NAT44 | NAT API | TS-002, S-07 | RFC tests |
| FR-302 | 02/CGNAT | NAT API | TS-003 S-08 | Translation test |
| FR-303 | 02/PBA | NAT API | TS-003 S-08 | Block log |
| FR-304 | 02/DET44 | NAT API | TS-003 S-08 | RFC 7422 |
| FR-305 | 02/NET44 | NAT API | TS-003 S-08 | Restart test |
| FR-306 | 02/NAT44 | NAT API | TS-003 S-08 | Exhaustion test |
| FR-307 | 02/NAT44 | NAT API | TS-002 | Timeout test |
| FR-308 | 07/CGNAT_LOGGING | Log API | TS-005 F-07/F-19 | Loss counter |
| FR-401 | 02/QOS | QoS API | TS-003 S-09 | Policing test |
| FR-402 | 02/HQOS | QoS API | TS-003 S-09 | Shaping test |
| FR-403 | 02/HQOS | QoS API | TS-003 S-09 | Parent test |
| FR-404 | 02/QOS | QoS API | TS-003 S-09 | Classification |
| FR-405 | 02/HQOS | QoS API | TS-003 S-09 | Latency test |
| FR-406 | 08/TELEMETRY | Telemetry | TS-003 S-11 | Counter dump |
| FR-407 | 02/HQOS | QoS API | TS-003 S-09 | CoA zero-loss |
| FR-501 | 06/SECURITY | Auth API | TS-003 S-11 | RBAC matrix |
| FR-502 | 06/SECURITY | OpenAPI | TS-003 S-11 | TLS test |
| FR-503 | 02/ACL | ACL API | TS-003 S-10 | ACL tests |
| FR-504 | 06/SECURITY | - | TS-005 F-12 | CoPP test |
| FR-505 | 01/CONTROL_PLANE | Config API | TS-002 | Commit tests |
| FR-506 | 07/AUDIT | Audit API | TS-005 F-26 | Tamper test |
| FR-507 | 08/CLI | CLI spec | TS-003 S-11 | Coverage matrix |
| FR-508 | 03/REST | OpenAPI | TS-002 | Contract tests |
| FR-509 | 08/SNMP | SNMP MIB | TS-003 S-11 | Walk/trap |
| FR-510 | 08/TELEMETRY | Telemetry | TS-003 S-11 | Stream test |
| FR-511 | 07/RETENTION | - | TS-005 F-21 | Clock test |
| FR-601 | 07/PTA | Log API | TS-003 S-13 | Field check |
| FR-602 | 07/CGNAT_LOGGING | Log API | TS-003 S-13 | Allocation check |
| FR-603 | 07/CGNAT_LOGGING | Log API | TS-003 S-13 | Latency check |
| FR-604 | 07/RETENTION | Config API | TS-003 S-13 | Retention test |
| FR-605 | 07/AUDIT | Audit API | TS-005 F-26 | Chain test |
| FR-606 | 07/PTA | Log API | TS-003 S-13 | Export check |

## 2. Non-functional requirements

| Requirement | Design | Test | Evidence |
|---|---|---|---|
| NFR-201 | 05/PERF | TS-004 B-08 | Benchmark record |
| NFR-202 | 05/PERF | TS-004 B-01/B-01A | Benchmark record |
| NFR-203 | 05/PERF | TS-004 B-08/B-17 | 24 h loss |
| NFR-204 | 05/PERF | TS-004 B-13 | Latency record |
| NFR-205 | 05/PERF | TS-004 B-14 | Jitter record |
| NFR-206 | 05/SCALE | TS-004 B-15 | Ramp record |
| NFR-207 | 05/SCALE | TS-004 B-16 | Churn record |
| NFR-208 | 05/SCALE | TS-004 B-15/B-17 | Scale record |
| NFR-209 | 01/PROCESS | TS-005 F-03 | Recovery record |
| NFR-210 | 01/PROCESS | TS-005 F-08 | Recovery record |
| NFR-211 | 01/CONTROL_PLANE | TS-004 B-20 | Commit time |
| NFR-212 | 05/MEMORY | TS-004 | Memory record |
| NFR-213 | 05/CPU_BUDGET | TS-004 | CPU record |
| NFR-214 | 01/PROCESS | TS-003 S-16 | 30-day soak |
| NFR-215 | 07/CGNAT_LOGGING | TS-005 F-07 | Loss record |
| NFR-216 | 06/SECURITY | TS-003 S-10 | Security report |
| NFR-217 | 01/PROCESS | TS-003 S-14 | Upgrade record |
| NFR-218 | 01/PROCESS | TS-003 S-01 | Boot record |

## 3. Coverage summary

| Area | Requirements | Traced | Coverage |
|---|---:|---:|---:|
| Platform | 7 | 7 | 100% |
| Routing | 10 | 10 | 100% |
| Subscriber | 11 | 11 | 100% |
| NAT | 8 | 8 | 100% |
| QoS | 7 | 7 | 100% |
| Security/management | 11 | 11 | 100% |
| Compliance | 6 | 6 | 100% |
| NFR | 18 | 18 | 100% |

Traceability is complete at the document level. Implementation evidence is produced per milestone.

## 4. Related documents

- `../00-overview/PRODUCT_REQUIREMENTS.md`
- `../09-testing/`
- `ACCEPTANCE_GATES.md`

---

## 5. Proposed expansion traceability (not yet canonical FR/NFR approval)

| Proposed requirement | Design | Test evidence required | Status |
|---|---|---|---|
| QOS-DIR-01: UP and DOWN subscriber policies are explicit | 02/QOS, 02/HQOS, Filter-Id model | 100K bidirectional policy test; CoA atomicity | Draft |
| ASN-CLS-01: ASN classification from generation-tagged BGP RIB mapping | 02/ASN classification, 04/PACKET_PIPELINE | MOAS/withdrawal/VRF/churn and PPS tests | Draft |
| FW-STATE-01: stateful firewall (if ADR-0024 accepted) | 02/STATEFUL_FIREWALL | state, exhaustion, flood, NAT integration tests | Proposed |
| CPU-28-01: 28-core, 100K sessions, 40G in + 40G out | 05/EXTREME_CPU_OPTIMIZATION | C28 packet-size/feature matrix | Draft |
| CPU-28-02: <=10% sustained / <=25% peak CPU objective | 05/CPU_BUDGET | per-core and total CPU benchmark evidence | Aspirational |
| CONC-01: zero deadlocks/permanent worker stalls | 05/EXTREME_CPU_OPTIMIZATION | stress, fault injection, watchdog evidence | Required, unverified |

These proposed identifiers do not change the canonical product requirement count until the owner
approves scope and the product requirements catalog is updated.


## 6. Compact platform and policy precedence traceability (draft)

| Proposed requirement | Design | Test evidence required | Status |
|---|---|---|---|
| CPU-28-TOPO: 28 physical cores arranged as 2 sockets x 14 | 01/HARDWARE_ABSTRACTION, 04/NUMA_DESIGN, 05/CPU_BUDGET | hwprobe topology test; CPU/socket/NUMA/SMT and NIC PCIe locality evidence | Topology confirmed; BOM pending |
| CPU-28-PERF: 100K sessions, 40G ingress + 40G egress, <=10% sustained / <=25% peak | 05/EXTREME_CPU_OPTIMIZATION, 05/PERFORMANCE_REQUIREMENTS | C28 packet-size/feature matrix; per-socket/per-worker CPU and raw counters | Aspirational / unverified |
| MEM-28: 28-core hugepage and runtime memory budget | 05/MEMORY_BUDGET, 04/MEMORY_OWNERSHIP | Per-NUMA hugepage/RSS/cgroup/peak-recovery measurements | Draft |
| POL-PREC-01: deterministic cross-domain policy precedence | 02/POLICY_PRECEDENCE, 02/QOS, 02/ACL_SECURITY | conflicting ACL/QoS/ASN/Filter-Id matrix; atomic CoA tests | Proposed; Q-39 open |

These supplemental rows do not alter the canonical 78 FR/NFR count until product approval and
formal requirement registration. The 2 x 14 physical-core topology is owner-confirmed; throughput,
CPU and memory performance remain unverified.


## RADIUS group steering traceability (proposed)

| Requirement | Design reference | Implementation owner | Validation evidence | Status |
|---|---|---|---|---|
| FR-213 | `02-subsystems/RADIUS_GROUP_STEERING.md` sections 1-2 | OpenAPI `RadiusGroup`; protobuf `aaa.proto`; Rust `vrouter-subscriber` | Multiple named groups with distinct auth/acct endpoints | Draft |
| FR-214 | `02-subsystems/RADIUS_GROUP_STEERING.md` section 3.1 | OpenAPI `Dot1qVlanMatch`; protobuf `Dot1qVlanMatch`; Rust Group Resolver | 802.1Q VLAN and attachment matching tests | Draft |
| FR-215 | `02-subsystems/RADIUS_GROUP_STEERING.md` section 3.2 | OpenAPI `QinQVlanMatch`; protobuf `QinQVlanMatch`; Rust Group Resolver | QinQ outer/inner tag matrix | Draft |
| FR-216 | `02-subsystems/RADIUS_GROUP_STEERING.md` section 3.3; OpenAPI `RadiusVlanMatch`; protobuf `RadiusVlanMatch` | Config validator | Overlap, ambiguity and no-match negative tests | Draft |
| FR-217 | `02-subsystems/RADIUS_GROUP_STEERING.md` section 4-5; REST/protobuf `Session.radius_group_*`; `GET /subscribers/sessions` `radius_group` filter | Subscriber session manager | Accounting remains pinned to original group after config change; pinned group visible via session list | Draft |
| FR-218 | `02-subsystems/RADIUS_GROUP_STEERING.md` section 6; global Filter-Id contract | Global QoS/HQoS registry | Same Filter-Id resolves identically across groups | Draft |

These supplemental rows are proposed and do not yet represent implementation or test completion.


## 7. G0 decision and waiver traceability (2026-12-05)

| Decision | Accepted ADR or record | Gate | Evidence or waiver |
|---|---|---|---|
| Q-05 | [ADR-0026](../10-decisions/ADR-0026.md); [OPEN_QUESTIONS.md](../12-validation/OPEN_QUESTIONS.md) | G0 | State matrix accepted; no waiver |
| Q-08 | [OPEN_QUESTIONS.md](../12-validation/OPEN_QUESTIONS.md); [G0_CLOSURE_PLAN.md](G0_CLOSURE_PLAN.md) section 4 | G0 | Candidate manifest approved; reference adapters TBD by Platform; W-03 |
| Q-10 | [ADR-0025](../10-decisions/ADR-0025.md) | G0 | WAL mandatory; broker optional; W-01 |
| Q-14 | [OPEN_QUESTIONS.md](../12-validation/OPEN_QUESTIONS.md); [G0_CLOSURE_PLAN.md](G0_CLOSURE_PLAN.md) section 6 | G0 | Study plan and no-minimum statement; W-04 |
| Q-22 | [OPEN_QUESTIONS.md](../12-validation/OPEN_QUESTIONS.md); [G0_CLOSURE_PLAN.md](G0_CLOSURE_PLAN.md) section 7 | G0 | No-BOM-claim; W-02 |
| Q-23 | [ADR-0025](../10-decisions/ADR-0025.md) | G0 | Shared with Q-10; W-01 |
| Q-24 | [ADR-0026](../10-decisions/ADR-0026.md) | G0 | State matrix, failure domains and future interfaces; no waiver |
| Q-30 | [OPEN_QUESTIONS.md](../12-validation/OPEN_QUESTIONS.md); [G0_CLOSURE_PLAN.md](G0_CLOSURE_PLAN.md) section 8 | G7 | G0 approach only; policy remains OPEN |

No FR/NFR was added or removed; the canonical trace remains 85/85. No error code was added or removed
at the G0 checkpoint; the registry then remained 82 defined and referenced. Waiver expiry is recorded in
[G0_CLOSURE_PLAN.md](G0_CLOSURE_PLAN.md) section 11 and in [ACCEPTANCE_GATES.md](ACCEPTANCE_GATES.md).


## 8. P0 foundation traceability (2026-12-05)

These rows map the authorized P0 skeleton to executable evidence. They do not approve a NIC, a
performance target, a BOM or any P1+ feature.

| P0 item | Requirement or contract | Implementation | Test evidence | Status |
|---|---|---|---|---|
| Workspace and dependency rules | `MODULE_BREAKDOWN.md` section 5; `AGENTS.md` source authorization | Root `Cargo.toml`, 19 members, `scripts/check_crate_graph.py` | `python3 scripts/check_crate_graph.py` | PASS |
| Protobuf bindings | 14 canonical files under `docs/03-interfaces/protobuf/` | `vrouter-proto/build.rs` tonic/prost codegen | `cargo test -p vrouter-proto` | PASS |
| Error, ID and time primitives | `ERROR_CODE_REGISTRY.md`; NFR-201 time discipline | `vrouter-common` | `cargo test -p vrouter-common` | PASS |
| Dataplane boundary | FR-005, NFR-209, NFR-210 | `vrouter-dp::DataplaneClient`, in-memory fake | `cargo test -p vrouter-dp` | PASS (boundary only) |
| Commit/rollback | FR-005, NFR-211 | `vrouter-config` candidate/running/startup and generation checks | `cargo test -p vrouter-config` (8 integration tests) | PASS (boundary only) |
| Phase-A hardware inventory | FR-008; `HWPROBE_IMPLEMENTATION_SPEC.md` section 3.1 | `vrouter-hwprobe::discovery` sysfs/procfs probe plus opt-in rtnetlink enrichment and ethtool/devlink collectors | `cargo test -p vrouter-hwprobe` fixture tests | PASS for sysfs/procfs, rtnetlink and collector parsing |
| Signed matrix and exact identity | FR-008; spec section 5 | `vrouter-hwprobe::matrix` Ed25519 verification, sequence/expiry/replay checks, duplicate-identity rejection and exact PCI match | Candidate, supported, unknown-ID, bad-signature, unsigned, expired, replay, duplicate and state-failure tests | PASS |
| Snapshot schema and atomic write | FR-008; `hwcaps-v1.schema.json`; spec section 3.3 | `vrouter-hwprobe::snapshot` validation and temp+fsync+rename; admission decision embedded | Schema-violation, atomic-publish and admission tests | PASS |
| Fail-closed admission | FR-008; spec section 5 | `AdmissionDecision` and BDF allow-list | Candidate, unknown, NUMA mismatch, missing PCIe, missing matrix, expired/replayed matrix and missing inventory tests | PASS |
| Probe CLI | FR-008; spec section 8 | `vrouter-hwprobe probe` with JSON/text output and exit codes 0/2/3/4 | CLI integration tests | PASS |
| Rust CI | `AGENTS.md` validation commands | `.github/workflows/rust.yml`, `deny.toml` | fmt, clippy, test, crate graph, cargo-deny | Local PASS; CI status authoritative |

P0 evidence is code and fixture evidence only; physical NIC qualification remains W-03 and
exact-SKU support remains open. The lab runbook [HWPROBE_LAB_RUNBOOK.md](HWPROBE_LAB_RUNBOOK.md)
defines evidence collection for NIC-Q-001/002/010 and does not promote any adapter.
