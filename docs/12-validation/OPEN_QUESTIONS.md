# Open Questions and Decisions Required

> Document ID: VROUTER-VAL-003 | Version: 0.4.0 | Status: Owner decisions recorded 2026-12-05; G0 passed with waivers W-01..W-04
> Phase: 4 | Last updated: 2026-12-05

**Recommendations in this document are not approvals.** A question moves to `APPROVED` only when
its named owner records an explicit approval. The 2026-12-05 owner decisions are recorded only for
Q-05, Q-08, Q-10, Q-14, Q-22, Q-23 and Q-24; Q-30 is reclassified to G7 and remains `OPEN`. Q-40's
project-owner approval and Q-08's candidate-manifest approval are recorded below. This register does
not declare the architecture complete.

## 1. Purpose

This is the single backlog for unresolved design inputs. It tracks Q-01 through Q-40, including resolved decisions, across compliance,
IPv6, performance, hardware, event pipeline, HA, operations, interoperability, subscriber policy, ASN
classification and firewall scope. The previous review record is retained in Appendix A.

The audit was performed against the complete repository: `00-overview`, `01-architecture`,
`02-subsystems`, `03-interfaces`, `04-dataplane`, `05-performance`, `06-security`, `07-compliance`,
`08-management`, `09-testing`, `10-decisions`, `11-implementation`, and `12-validation`.

## 2. Classification scheme

The requested labels mix decision authority and timing. To avoid losing information, every question has
exactly one **decision class** and exactly one **gate status**.

| Decision class | Meaning | Final approval |
|---|---|---|
| OWNER DECISION | Product, Legal, Compliance, SRE, Platform or Security owner must decide | Named owner |
| ENGINEERING DECISION | Engineering must investigate and recommend; architecture owner approves | Architecture owner |
| HYBRID DECISION | Technical analysis and owner approval are both required | Named owner + architecture owner |

| Gate status | Meaning |
|---|---|
| BLOCKING | The named gate cannot close until this is approved |
| POST-GA | May remain unresolved after the initial release; no v1 dependency |

## 3. Status legend

| Status | Meaning |
|---|---|
| OPEN | No approved decision; a default may exist for lab use only |
| PROPOSED | A technical recommendation exists but is not approved |
| APPROVED | Explicit owner approval recorded in this register or a superseding ADR |
| DEFERRED | Deliberately postponed to post-GA; no v1 claim |

## 4. Summary register

| ID | Question | Decision class | Gate status | Owner | Status | Prior review |
|---|---|---|---|---|---|---|
| Q-01 | PTA retention per event class | OWNER DECISION | BLOCKING — G6/GA | Legal/Compliance | OPEN | Keep |
| Q-02 | Per-flow vs block/binding NAT logging | HYBRID DECISION | BLOCKING — G4/G6 | Legal/Compliance + Performance | OPEN | Revise |
| Q-03 | Lawful access procedure and authority authentication | OWNER DECISION | POST-GA | Legal/Security | DEFERRED | Keep |
| Q-04 | Data residency, encryption and key management | OWNER DECISION | BLOCKING — G6/GA | Legal/Security | OPEN | Keep |
| Q-05 | Multi-node HA requirement and v1 posture | HYBRID DECISION | BLOCKING — G0 (state model); POST-GA (HA feature) | Product/Architecture | APPROVED BY PROJECT/ARCHITECTURE OWNER (2026-12-05) — ADR-0026; single-node v1 | Revise |
| Q-06 | 200 Gbps measurement basis | ENGINEERING DECISION | BLOCKING — G1 | Performance/QA | PROPOSED | Revise |
| Q-07 | 64-byte per-port vs aggregate target | ENGINEERING DECISION | BLOCKING — G1 | Performance/QA | PROPOSED | Revise |
| Q-08 | Supported NIC list, firmware and DPDK | ENGINEERING DECISION | BLOCKING — G0 | Platform | APPROVED AS CANDIDATE MANIFEST (2026-12-05) — all SKUs candidate-only; reference adapters TBD by Platform; NIC-Q evidence waived W-03 | Revise |
| Q-09 | SNMP enterprise number | OWNER DECISION | BLOCKING — G6 | Platform | OPEN | Change |
| Q-10 | Durable log buffer technology | ENGINEERING DECISION | BLOCKING — G0 | Architecture | APPROVED (2026-12-05) — ADR-0025; WAL mandatory, broker optional; comparison waived W-01 | Revise |
| Q-11 | IPv6 scope: native core vs transition | HYBRID DECISION | BLOCKING — G3 | Product/IPv6 | RESOLVED BY ADR-0022 — native dual-stack core | Change |
| Q-12 | Stateful firewall roadmap | OWNER DECISION | POST-GA | Product/Security | RESOLVED BY ADR-0023 — stateless ACL v1; stateful deferred | Keep |
| Q-13 | ML/AI features | OWNER DECISION | POST-GA | Product | DEFERRED | Keep |
| Q-14 | Minimum hardware sizing | ENGINEERING DECISION | BLOCKING — G0 | Platform/Performance | APPROVED (2026-12-05) — study plan + no-minimum statement; results waived W-04 | Revise |
| Q-15 | Upgrade window and rollback | HYBRID DECISION | BLOCKING — G8 | SRE/Product | PROPOSED | Revise |
| Q-16 | Backup/restore RPO/RTO | HYBRID DECISION | BLOCKING — G6 | SRE/Legal | OPEN | Revise |
| Q-17 | Tenant model | OWNER DECISION | BLOCKING — G2 | Product | OPEN | Keep |
| Q-18 | RADIUS vendor interoperability | HYBRID DECISION | BLOCKING — G3 | QA/Product | OPEN | Keep |
| Q-19 | IPv6 transition feature decomposition | HYBRID DECISION | BLOCKING — G3/G4 | Product/IPv6 | OPEN | New audit |
| Q-20 | IPv6 subscriber lifecycle, ND/RA and PD scale | ENGINEERING DECISION | BLOCKING — G3 | IPv6/Subscriber | PROPOSED | New audit |
| Q-21 | Comprehensive performance benchmark model | ENGINEERING DECISION | BLOCKING — G1/G7 | Performance/QA | PROPOSED | New audit |
| Q-22 | Exact R640 BOM, PCIe, NUMA and memory population | ENGINEERING DECISION | BLOCKING — G0 | Platform | APPROVED AS NO-BOM-CLAIM (2026-12-05) — signed BOM waived W-02; 2 x 100G defined per profile | New audit |
| Q-23 | Event pipeline option comparison and selection | ENGINEERING DECISION | BLOCKING — G0 | Architecture | APPROVED (2026-12-05) — ADR-0025; shared with Q-10; comparison waived W-01 | New audit |
| Q-24 | HA state ownership, recovery and future sync interfaces | HYBRID DECISION | BLOCKING — G0 (state model); POST-GA (HA feature) | Architecture/Product | APPROVED (2026-12-05) — ADR-0026; state matrix/failure domains/future interfaces | New audit |
| Q-25 | PTA time synchronization accuracy and timestamp format | OWNER DECISION | BLOCKING — G6 | Legal/Compliance + SRE | OPEN | New audit |
| Q-26 | Session metadata vs payload retention | OWNER DECISION | BLOCKING — G6 | Legal/Compliance | OPEN | New audit |
| Q-27 | Legal hold authority and duration | OWNER DECISION | BLOCKING — G6 | Legal/Compliance | OPEN | New audit |
| Q-28 | Breach notification and penalties | OWNER DECISION | POST-GA | Legal/Compliance | DEFERRED | New audit |
| Q-29 | RADIUS IPv6 attributes and accounting | ENGINEERING DECISION | BLOCKING — G3 | Subscriber/AAA | PROPOSED | New audit |
| Q-30 | DPDK/VPP/NIC firmware support and upgrade policy | ENGINEERING DECISION | BLOCKING — G7 (G0 approach only) | Platform/Security | OPEN — G7 decision; G0 records approach only | New audit |
| Q-40 | Named RADIUS group schema and VLAN steering | HYBRID DECISION | OWNER DECISION CLOSED; implementation acceptance remains G3 | Subscriber/AAA + Architecture + Product | APPROVED BY PROJECT OWNER (2026-12-04) | New design |

## 5. Detailed register

### Q-01 — PTA retention per event class

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | BLOCKING — G6/GA |
| Owner | Legal/Compliance |
| Status | OPEN — lab placeholder only; not approved |
| Prior review | Keep (2026-12-03) |
| Question | What retention period is legally required for each event class: session, NAT block/binding, NAT per-flow, authentication failure, CoA/DM, config/audit, and exported reports? |
| Technical finding | `RETENTION_POLICY.md` uses 90 days for session and NAT block/binding, 30 days for per-flow, and 1 year for audit, but explicitly labels them placeholders, not recommendations. `PTA_REQUIREMENTS.md` section 6 says no period is asserted. `CGNAT_LOGGING.md` section 9 says retention is a legal input. No regulator text or legal opinion exists in the repository. |
| Recommended decision | Keep the placeholders for lab use only. Legal/Compliance must issue a written retention schedule per event class. Product must enforce it as configuration, with legal hold and audited deletion. No compliance claim until approved. |
| Reasoning and trade-offs | Retention drives storage, deletion, backup expiry, and legal risk. A longer period increases cost and privacy exposure; a shorter period may destroy required evidence. Engineering cannot infer the legal period. |
| Dependencies | Q-02 (per-flow volume), Q-26 (metadata vs payload), Q-27 (legal hold) |
| If unresolved | No PTA compliance claim; storage sizing remains provisional; deletion policy cannot be validated; audit findings remain open. |
| References | `../07-compliance/PTA_REQUIREMENTS.md` sections 6 and 8; `../07-compliance/RETENTION_POLICY.md` sections 2 and 9; `../07-compliance/CGNAT_LOGGING.md` section 9; `../10-decisions/ADR-0014.md` |

### Q-02 — Per-flow vs block/binding NAT logging

| Field | Entry |
|---|---|
| Decision class | HYBRID DECISION |
| Gate status | BLOCKING — G4/G6 |
| Owner | Legal/Compliance + Performance |
| Status | OPEN — block/binding is the lab default, not an approved compliance mode |
| Prior review | Revise (2026-12-03) |
| Question | Does the regulator require per-flow NAPT logging, or are PBA/DET44 block/binding records sufficient? If per-flow is required, for which subscribers, time windows, and retention? |
| Technical finding | `CGNAT_LOGGING.md` section 3.1 compares both modes. PBA and DET44 log block/binding events; per-flow NAPT logs two events per flow. `MEMORY_BUDGET.md` section 7.1 shows 50K events/s for 30 days is about 39 TB raw at 300 B/record, versus about 1.8 GB for PBA-only planning. `PBA.md` and `DET44.md` state that block/binding plus session records can resolve an outside tuple; `DET44.md` explicitly says legal review may still require per-flow logs. No measured dataplane cost or legal acceptance exists. |
| Recommended decision | Keep block/binding as the default lab mode. Implement per-flow as a bounded, explicitly sized optional mode with sampling and retention controls. Do not declare per-flow mandatory or optional until Legal/Compliance and Performance approve the comparison. |
| Reasoning and trade-offs | Block/binding preserves traceability at low volume and low cost. Per-flow gives the strongest connection-level evidence but raises storage by orders of magnitude, increases dataplane/collector CPU, and raises loss risk during churn. A hybrid mode (per-flow for selected subscribers/time windows) may satisfy both, but it must be legally accepted and operationally bounded. |
| Dependencies | Q-01 (retention), Q-10/Q-23 (pipeline capacity), Q-29 (IPv6 logging) |
| If unresolved | Cannot state that the logging mode satisfies PTA; storage and performance plans remain uncertain; a late per-flow mandate would force a redesign of capacity and retention. |
| References | `../07-compliance/CGNAT_LOGGING.md` section 3.1; `../07-compliance/PTA_REQUIREMENTS.md` section 8.2; `../07-compliance/RETENTION_POLICY.md` section 2; `../02-subsystems/PBA.md` section 6; `../02-subsystems/DET44.md` section 5; `../05-performance/MEMORY_BUDGET.md` section 7.1; `../10-decisions/ADR-0010.md` |

### Q-03 — Lawful access procedure and authority authentication

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | POST-GA (becomes BLOCKING if a legal mandate applies before GA) |
| Owner | Legal/Security |
| Status | DEFERRED — out of v1, hooks only |
| Prior review | Keep (2026-12-03) |
| Question | What lawful-access procedure, requesting-authority authentication, approval workflow, data minimization, and audit evidence are required? |
| Technical finding | `PTA_REQUIREMENTS.md` section 5.1 documents extensibility: dedicated role, dual control, break-glass, read-only access, versioned API, audit chain, no forwarding-path hook. No legal procedure or authority-authentication standard is defined. `SECURITY_ARCHITECTURE.md` defines RBAC, mTLS, and audit but not lawful-access roles. |
| Recommended decision | Keep lawful intercept out of v1. Preserve the documented hooks. Do not implement or advertise lawful intercept until Legal/Security approve a separate design and ADR. If a mandate appears before GA, promote this to BLOCKING and design it before release. |
| Reasoning and trade-offs | Lawful access is jurisdiction-specific and high-risk. A generic hook is safe only if it does not weaken the baseline. Implementing it without legal approval creates privacy and compliance exposure. |
| Dependencies | Q-04 (residency/encryption), Q-27 (legal hold), Q-01 (retention) |
| If unresolved | Cannot serve a lawful-intercept mandate; must not claim the capability. No v1 architecture impact if no mandate applies. |
| References | `../07-compliance/PTA_REQUIREMENTS.md` sections 5 and 5.1; `../06-security/SECURITY_ARCHITECTURE.md` sections 3, 4 and 10; `../10-decisions/ADR-0019.md` |

### Q-04 — Data residency, encryption and key management

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | BLOCKING — G6/GA |
| Owner | Legal/Security |
| Status | OPEN — on-prem and encryption are defaults, not approved legal positions |
| Prior review | Keep (2026-12-03) |
| Question | Is on-prem-only deployment required? What data-residency, encryption-at-rest, encryption-in-transit, key-custody, rotation, and export restrictions apply? |
| Technical finding | `SECURITY_ARCHITECTURE.md` sections 4, 5, 5.1 and 5.2 define TLS 1.3, encrypted keystore, key rotation, backup encryption, and fail-closed behavior. `PTA_REQUIREMENTS.md` section 8.5 lists data residency and encryption as open legal questions. No jurisdiction-specific residency or key-custody requirement exists in the repository. |
| Recommended decision | Approve the on-prem appliance and the documented encryption/key-management baseline as the technical default. Legal must specify residency, cross-border transfer, key custody, and export restrictions. Do not add a cloud dependency. |
| Reasoning and trade-offs | On-prem simplifies residency but raises site security and key-custody obligations. Encryption protects data but key loss can destroy evidence; escrow and rotation need dual control. |
| Dependencies | Q-01 (retention), Q-16 (backup), Q-27 (legal hold) |
| If unresolved | Deployment may violate residency rules; key-management assumptions may be wrong; compliance claim blocked. |
| References | `../06-security/SECURITY_ARCHITECTURE.md` sections 4, 5, 5.1 and 5.2; `../07-compliance/PTA_REQUIREMENTS.md` section 8.5; `../07-compliance/RETENTION_POLICY.md` section 2.1 |

### Q-05 — Multi-node HA requirement and v1 posture (ADR-0021, extended by ADR-0026)

| Field | Entry |
|---|---|
| Decision class | HYBRID DECISION |
| Gate status | BLOCKING — G0 for v1 scope; POST-GA for the HA feature |
| Owner | Product/Architecture |
| Status | APPROVED — single-node v1 and state matrix accepted (2026-12-05); ADR-0026 |
| Owner decision | Approved by Ahsan (project owner and architecture owner) on 2026-12-05. Evidence: [G0_CLOSURE_PLAN.md](../11-implementation/G0_CLOSURE_PLAN.md) section 3; [ADR-0026](../10-decisions/ADR-0026.md). |
| Prior review | Revise (2026-12-03) |
| Question | Is single-node v1 acceptable, and what state ownership, persistence, recovery, failure-domain, and future synchronization commitments must v1 make so HA is not prohibitively difficult later? |
| Technical finding | `ADR-0021` selects single-node v1 and documents future HA state classes and synchronization principles. `PROCESS_ARCHITECTURE.md` defines process restart and A/B upgrade. `ADR-0007` makes the Subscriber Service authoritative with 30 s checkpoints. ADR-0026 now records the ownership/persistence/recovery matrix, failure domains and future interfaces; RPO/RTO remain TBD. |
| Recorded decision | Single-node v1 with no HA claim; the state matrix, failure domains and future interfaces in ADR-0026 are accepted. RPO/RTO remain TBD, and any HA implementation requires a new accepted ADR. |
| Reasoning and trade-offs | Single-node shortens v1 but drops sessions on node loss. If state ownership and recovery boundaries are not separated now, future HA requires invasive redesign. Documenting HA hooks does not make v1 HA. |
| Dependencies | Q-24 (state model and sync interfaces), Q-15 (upgrade), Q-16 (backup) |
| If unresolved | Product may promise HA that v1 cannot deliver; future HA cost and risk increase; node-loss SLA remains undefined. |
| References | `../10-decisions/ADR-0021.md`; `../10-decisions/ADR-0007.md`; `../01-architecture/PROCESS_ARCHITECTURE.md` section 4; `../00-overview/SYSTEM_SCOPE.md` A-01 |

### Q-06 — 200 Gbps measurement basis

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G1 |
| Owner | Performance/QA |
| Status | PROPOSED — 200 Gbps is a target, not a measured result |
| Prior review | Revise (2026-12-03) |
| Question | What exactly does "200 Gbps" mean: unidirectional, bidirectional, aggregate, which ports, which packet sizes, which protocol, and which feature set? |
| Technical finding | `PERFORMANCE_REQUIREMENTS.md` section 3 defines 200 Gbps as 100G ingress + 100G egress at a fixed bidirectional IMIX 1:1 profile. The matrix does not separately report unidirectional, bidirectional, and aggregate results; IPv4 and IPv6 routing are not separate rows; combined NAT+QoS+subscriber+accounting is not a row. `BENCHMARK_PLAN.md` has IMIX and NAT/QoS cases but not the full separation. No benchmark record exists. |
| Recommended decision | Adopt the measurement model in `TECHNICAL_RECOMMENDATIONS.md` section 3. Report per-port, bidirectional, and aggregate results separately. Treat 200 Gbps as an unverified target until a complete benchmark record exists. |
| Reasoning and trade-offs | "200 Gbps" can mean 100G in + 100G out, 200G one-way, or 200G per direction. Without a definition, pass/fail is ambiguous. A larger matrix costs lab time but prevents false claims. |
| Dependencies | Q-07 (64 B), Q-21 (full matrix), Q-22 (hardware BOM) |
| If unresolved | Acceptance is ambiguous; marketing may overclaim; hardware may be purchased for the wrong target. |
| References | `../05-performance/PERFORMANCE_REQUIREMENTS.md` sections 3 and 4; `../05-performance/BENCHMARK_PLAN.md`; `../09-testing/PERFORMANCE_TEST_STRATEGY.md`; `TECHNICAL_RECOMMENDATIONS.md` section 3 |

### Q-07 — 64-byte per-port vs aggregate target

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G1 |
| Owner | Performance/QA |
| Status | PROPOSED — current per-port target is hardware-dependent and unverified |
| Prior review | Revise (2026-12-03) |
| Question | Is the 64-byte target per port, per direction, or aggregate across all ports, and what is the pass criterion at 64 B? |
| Technical finding | `PERFORMANCE_REQUIREMENTS.md` T-01 targets 100 Gbps per port per direction at 64 B (148.8 Mpps), and T-01A adds an aggregate 64 B measurement. `BENCHMARK_PLAN.md` B-01/B-01A follow the same split. DPDK reference reports show 2 x 100G 64 B zero-loss throughput at 71.88% (ConnectX-6 Dx) and 76.8% (E810-2CQDA2) of 200G line rate on vendor test platforms; 128 B reaches 84.75-90.15%, and 256 B and above reach line rate. These are `l3fwd` results, not vRouter results. |
| Recommended decision | Keep per-port and aggregate 64 B tests separate. Treat 100G per port at 64 B as hardware-dependent, not guaranteed. Do not promise 200G aggregate at 64 B. Report the exact port count, direction, and feature set. |
| Reasoning and trade-offs | 64 B stresses packet processing and PCIe/NUMA; NAT, ACL, QoS, and logging reduce throughput further. A per-port result does not imply aggregate line rate. |
| Dependencies | Q-06 (definition), Q-21 (matrix), Q-22 (PCIe/NUMA) |
| If unresolved | False line-rate claims; incorrect hardware sizing; acceptance disputes. |
| References | `../05-performance/PERFORMANCE_REQUIREMENTS.md` T-01/T-01A; `../05-performance/BENCHMARK_PLAN.md` B-01/B-01A; `TECHNICAL_RECOMMENDATIONS.md` sections 3 and 4 |

### Q-08 — Supported NIC list, firmware and DPDK (candidate manifest approved 2026-12-05)

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G0 |
| Owner | Platform |
| Status | APPROVED AS CANDIDATE MANIFEST — all SKUs candidate-only; reference adapters TBD by Platform; NIC-Q-001..014 evidence waived W-03 |
| Owner decision | Approved by Ahsan (project owner and architecture owner) on 2026-12-05 as a candidate manifest only. No SKU is qualified or supported. Reference adapters: TBD by Platform. Evidence: [G0_CLOSURE_PLAN.md](../11-implementation/G0_CLOSURE_PLAN.md) section 4; waiver W-03. |
| Prior review | Revise (2026-12-03) |
| Question | Which exact Intel and NVIDIA/Mellanox adapter SKUs, firmware, drivers, DPDK PMDs, PCIe configurations, RSS/queue limits and offloads are qualified? |
| Confirmed baseline | Standard PCIe Ethernet adapters from Intel and NVIDIA/Mellanox using upstream DPDK PMDs. Port-rate classes in scope: 10G, 25G, 40G, 100G, 200G and 400G. Intel candidate PMDs: `ixgbe`, `i40e`, `ice`; NVIDIA/Mellanox candidate PMD: `mlx5`. |
| Recorded decision | Use `NIC_QUALIFICATION_MATRIX.md` as the candidate SKU inventory: Intel X520-DA2, X710-DA2, XXV710-DA2, XL710-QDA2, E810-CQDA2, E830-CQDA2; NVIDIA ConnectX-8 C8180 (900-9X81E-00EX-ST0) and C8240 (900-9X81Q-00CN-ST0). All remain candidate/unvalidated. Reference adapters: TBD by Platform. NIC-Q-001..014 and the exact PCI IDs/software/host tuple are waived W-03 until G1. No family-wide certification or throughput guarantee. |
| Reasoning and trade-offs | The owner has selected the vendor and speed-class envelope, but NIC model variants, PCIe topology and firmware combinations remain materially different. |
| Dependencies | Q-14 (sizing), Q-22 (reference BOM), Q-30 (firmware/upgrade policy), Q-38 (compact NIC topology) |
| If unresolved | The platform cannot publish a qualified model list or claim line-rate performance for any untested SKU. |
| References | `../01-architecture/HARDWARE_ABSTRACTION.md`; `../01-architecture/NIC_QUALIFICATION_MATRIX.md`; `../01-architecture/HWPROBE_IMPLEMENTATION_SPEC.md`; `../05-performance/BENCHMARK_PLAN.md`; `../10-decisions/ADR-0020.md` |

### Q-09 — SNMP enterprise number

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | BLOCKING — G6 |
| Owner | Platform |
| Status | OPEN — 99999 is an unassigned placeholder |
| Prior review | Change (2026-12-03) |
| Question | Which IANA Private Enterprise Number is assigned to the product, and when will the MIBs be regenerated with the assigned base OID? |
| Technical finding | `SNMP_ARCHITECTURE.md` section 4 uses `1.3.6.1.4.1.99999` and explicitly states that 99999 is an unregistered placeholder, not an assigned PEN. No IANA registration record exists in the repository. `ACCEPTANCE_GATES.md` G6 allows a documented limitation, but production use requires a valid PEN. |
| Recommended decision | Keep 99999 as a placeholder only. Obtain or verify an IANA PEN, replace the base OID, regenerate `VROUTER-MIB` and `VROUTER-NOTIFICATION-MIB`, and retest walk/trap. Do not invent a number. |
| Reasoning and trade-offs | An unregistered PEN can collide with another organization and invalidates MIB distribution. Waiting for a PEN does not block design, but it blocks production SNMP registration. |
| Dependencies | None technical; Q-30 for release packaging |
| If unresolved | SNMP OIDs are not production-safe; MIB distribution is invalid; G6 cannot claim registration. |
| References | `../08-management/SNMP_ARCHITECTURE.md` section 4; `../11-implementation/ACCEPTANCE_GATES.md` G6; `../10-decisions/ADR-0018.md` |

### Q-10 — Durable log buffer technology (ADR-0025)

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G0 |
| Owner | Architecture |
| Status | APPROVED — WAL mandatory, broker optional, WAL + direct ClickHouse default (2026-12-05); ADR-0025 |
| Owner decision | Approved by Ahsan (project owner and architecture owner) on 2026-12-05. Evidence: [G0_CLOSURE_PLAN.md](../11-implementation/G0_CLOSURE_PLAN.md) section 5; [ADR-0025](../10-decisions/ADR-0025.md); waiver W-01. |
| Prior review | Revise (2026-12-03) |
| Question | Which durable log buffer architecture is selected: native bounded queues plus WAL, Kafka-compatible broker, Redpanda, or direct durable logging? |
| Technical finding | `ADR-0014` and `ADR-0015` selected a broker abstraction; `ADR-0025` now makes the local WAL mandatory, the broker optional and WAL + direct ClickHouse the G0 default. `CGNAT_LOGGING.md` shows ring -> collector -> broker -> ClickHouse with a disk spool. No measured comparison of throughput, durability, backpressure, recovery, CPU/RAM, or operational complexity exists; that comparison is waived W-01. No design places a synchronous broker/DB write in the fast path. |
| Recorded decision | Make a bounded local WAL/spool mandatory for durability; keep the broker optional behind a Kafka-compatible abstraction; use WAL + direct ClickHouse as the G0 default. The measured comparison is waived W-01 until G4. Do not make Redpanda mandatory. |
| Reasoning and trade-offs | A broker adds durability and replay but also CPU/RAM, operations, and license/lock-in risk. A WAL plus direct sink is simpler but must prove replay and recovery. Native queues alone lose data on process crash. |
| Dependencies | Q-02 (per-flow volume), Q-23 (pipeline comparison) |
| If unresolved | G0 cannot select the logging architecture; capacity and operations plans are speculative; license risk remains. |
| References | `../10-decisions/ADR-0014.md`; `../10-decisions/ADR-0015.md`; `../07-compliance/CGNAT_LOGGING.md` sections 4 and 5; `TECHNICAL_RECOMMENDATIONS.md` section 5 |

### Q-11 — IPv6 scope: native core vs transition (resolved by ADR-0022)

| Field | Entry |
|---|---|
| Decision class | HYBRID DECISION |
| Gate status | CLOSED — DESIGN DECISION; G3 implementation acceptance remains separate |
| Owner | Product/IPv6 |
| Status | RESOLVED BY ADR-0022 — native dual-stack core; transition subset separate |
| Prior review | Change (2026-12-03) |
| Question | Is native dual-stack IPv6 a core v1 requirement, with NAT64/DNS64/464XLAT as separately scoped transition features? |
| Technical finding | `ADR-0022` selects native dual-stack core plus 464XLAT/NAT64/DNS64. `SYSTEM_SCOPE.md` A-02 and `PRODUCT_REQUIREMENTS.md` FR-001/101/102/103/104/201/202/205/503/504 align. `IPV6.md` covers forwarding, ND/RA, DHCPv6/PD, dual-stack, routing, ACL/QoS, and NAT64. The transition features are not decomposed into separate requirements, logging schema, performance targets, or acceptance tests. |
| Recommended decision | Approve native dual-stack IPv6, including BGP/OSPFv3/IS-IS, PPPoE IPv6CP, IPoE, DHCPv6/PD, RADIUS IPv6 attributes/accounting, IPv6 subscriber management, ACL/QoS, ND/RA, and session lifecycle, as mandatory v1. Scope NAT64/DNS64/464XLAT separately under Q-19. |
| Reasoning and trade-offs | Native dual-stack is required by operators and is already the architecture. Restricting IPv6 to transition mechanisms would be a major redesign. Separating transition features keeps their extra logging/performance scope bounded. |
| Dependencies | Q-19 (transition features), Q-20 (IPv6 lifecycle/scale), Q-29 (RADIUS IPv6) |
| If unresolved | IPv6 scope remains ambiguous; implementation and test planning cannot be baselined; transition work may be conflated with core IPv6. |
| References | `../10-decisions/ADR-0022.md`; `../00-overview/SYSTEM_SCOPE.md` A-02; `../00-overview/PRODUCT_REQUIREMENTS.md` FR-001/101-104/201/202/205/503/504; `../02-subsystems/IPV6.md`; `TECHNICAL_RECOMMENDATIONS.md` section 2 |

### Q-12 — Stateful firewall roadmap (resolved by ADR-0023)

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | POST-GA |
| Owner | Product/Security |
| Status | RESOLVED BY ADR-0023 — stateless ACL only in v1; stateful firewall excluded |
| Prior review | Keep (2026-12-03) |
| Question | Is a stateful firewall, ALG, IPS, or application identification required in v1, or is stateless ACL plus CoPP sufficient? |
| Technical finding | `ADR-0023` selects stateless ACLs, CoPP, uRPF, DHCP snooping, and management ACLs. It explicitly excludes stateful conntrack, ALG, IPS, and app-ID; NAT is not presented as a firewall. `SECURITY_ARCHITECTURE.md` and `ACL_SECURITY.md` align. |
| Recommended decision | Keep stateful firewall out of v1. State the limitation explicitly. Require a new ADR with conntrack, ALG, logging, and performance budgets before any v2 work. |
| Reasoning and trade-offs | Stateful inspection is a separate product with major performance and logging implications. Calling NAT a firewall would be misleading. |
| Dependencies | None for v1; Q-13 (ML) independent |
| If unresolved | Customer expectations may exceed the product; no architecture impact if the limitation is documented. |
| References | `../10-decisions/ADR-0023.md`; `../06-security/SECURITY_ARCHITECTURE.md`; `../02-subsystems/ACL_SECURITY.md` |

### Q-13 — ML/AI features

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | POST-GA |
| Owner | Product |
| Status | DEFERRED — no ML/AI in v1 |
| Prior review | Keep (2026-12-03) |
| Question | Are ML/AI features required in v1, and may the forwarding or control loop depend on an ML/AI service? |
| Technical finding | `SYSTEM_SCOPE.md` A-07 and `PRODUCT_REQUIREMENTS.md` explicit non-requirements exclude ML/AI from the forwarding path and control loop. No ML dependency exists in the architecture. |
| Recommended decision | Keep ML/AI out of v1. Do not add a dependency, data pipeline, or telemetry commitment for it. Revisit post-GA with a separate design. |
| Reasoning and trade-offs | ML/AI adds non-determinism, resource cost, and operational complexity. It is not required for v1. |
| Dependencies | None |
| If unresolved | No v1 impact; a future feature gap only. |
| References | `../00-overview/SYSTEM_SCOPE.md` A-07; `../00-overview/PRODUCT_REQUIREMENTS.md` section 3 |

### Q-14 — Minimum hardware sizing

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G0 |
| Owner | Platform/Performance |
| Status | APPROVED — study plan and no-minimum statement (2026-12-05); results waived W-04 |
| Owner decision | Approved by Ahsan (project owner and architecture owner) on 2026-12-05. Evidence: [G0_CLOSURE_PLAN.md](../11-implementation/G0_CLOSURE_PLAN.md) section 6; waiver W-04. |
| Prior review | Revise (2026-12-03) |
| Question | What are the supported minimum, recommended, and maximum hardware configurations for 10K, 50K, and 100K subscribers with the required feature mix? |
| Technical finding | `PERFORMANCE_REQUIREMENTS.md` section 2 defines an R640 measurement baseline, not a minimum. `HARDWARE_ABSTRACTION.md` section 8.1 requires a sizing study but none has been run. `CPU_BUDGET.md` and `MEMORY_BUDGET.md` are design budgets, not measurements. The reference platform also has BOM ambiguities (Q-22). |
| Recorded decision | Approve the sizing study plan and the no-minimum statement. Study results are waived W-04 until G3; no minimum, recommended or maximum configuration is asserted at G0. Do not assert 16 cores/64 GB/2x100G as universal. |
| Reasoning and trade-offs | Subscriber scale, NAT, QoS, logging, and database placement change CPU/memory/NIC needs. A single minimum either overprices small deployments or under-sizes large ones. |
| Dependencies | Q-08 (NIC), Q-22 (BOM), Q-30 (firmware) |
| If unresolved | Deployment sizing is guesswork; performance failures and cost overruns; support matrix cannot be published. |
| References | `../05-performance/PERFORMANCE_REQUIREMENTS.md` section 2; `../01-architecture/HARDWARE_ABSTRACTION.md` section 8.1; `../05-performance/CPU_BUDGET.md`; `../05-performance/MEMORY_BUDGET.md`; `TECHNICAL_RECOMMENDATIONS.md` section 4 |

### Q-15 — Upgrade window and rollback

| Field | Entry |
|---|---|
| Decision class | HYBRID DECISION |
| Gate status | BLOCKING — G8 |
| Owner | SRE/Product |
| Status | PROPOSED — 10 minutes is provisional |
| Prior review | Revise (2026-12-03) |
| Question | What upgrade mechanism, maintenance window, session impact, and rollback time are acceptable? |
| Technical finding | `PROCESS_ARCHITECTURE.md` section 4.1 defines A/B upgrade, checkpoint, switch, migration, verify, and rollback. It states that 10 minutes is provisional and that a dataplane ABI change is a separate outage. Session preservation is best-effort. No drill record exists. |
| Recommended decision | Keep 10 minutes as a provisional target. Require a drill record with mechanism, session impact (preserved/re-authenticated/lost), forwarding outage, and rollback time on named hardware. Do not claim hitless upgrade. |
| Reasoning and trade-offs | A/B reduces rollback risk but control-plane pause and schema migration can still affect sessions. A dataplane ABI change cannot be hitless. |
| Dependencies | Q-05 (HA posture), Q-16 (backup) |
| If unresolved | SLA and maintenance promises are unsupported; rollback may fail in production. |
| References | `../01-architecture/PROCESS_ARCHITECTURE.md` section 4.1; `../00-overview/PRODUCT_REQUIREMENTS.md` NFR-217; `../11-implementation/ACCEPTANCE_GATES.md` G8; `TECHNICAL_RECOMMENDATIONS.md` section 7 |

### Q-16 — Backup/restore RPO/RTO

| Field | Entry |
|---|---|
| Decision class | HYBRID DECISION |
| Gate status | BLOCKING — G6 |
| Owner | SRE/Legal |
| Status | OPEN — technical baseline proposed; RPO/RTO not approved |
| Prior review | Revise (2026-12-03) |
| Question | What are the required RPO/RTO and retention for configuration, subscriber/NAT checkpoints, audit anchors, and logs, and what restore evidence is required? |
| Technical finding | `RETENTION_POLICY.md` section 2.1 requires change-triggered plus daily full backups, encryption, manifest, monthly restore tests, and separate log retention/RPO. `SECURITY_ARCHITECTURE.md` section 5.2 defines backup encryption. RPO/RTO are explicitly `TBD`. |
| Recommended decision | Approve the technical backup baseline. SRE/Legal set RPO/RTO per data class. Require a monthly restore drill and a manifest/hash check. Do not claim a recovery objective without evidence. |
| Reasoning and trade-offs | Change-triggered backups reduce config loss but increase I/O. Daily full backups are simpler but have a larger RPO. Logs and config have different legal/operational value. |
| Dependencies | Q-01 (retention), Q-04 (keys), Q-27 (legal hold) |
| If unresolved | Data-loss exposure and compliance risk; restore may not meet an SLA. |
| References | `../07-compliance/RETENTION_POLICY.md` section 2.1; `../06-security/SECURITY_ARCHITECTURE.md` section 5.2; `TECHNICAL_RECOMMENDATIONS.md` section 7 |

### Q-17 — Tenant model

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | BLOCKING — G2 |
| Owner | Product |
| Status | OPEN — single operator is proposed |
| Prior review | Keep (2026-12-03) |
| Question | Is v1 a single-operator appliance, or must it provide multi-tenant administration, quotas, billing, and tenant-scoped APIs? |
| Technical finding | `VRF.md` section 1.1 states VRF/subscriber isolation/RBAC are not multi-tenancy. `SECURITY_ARCHITECTURE.md` defines operator roles, not tenant roles. No tenant object, quota, billing, or delegated administration exists. |
| Recommended decision | Confirm single-operator v1. Do not describe VRF as a tenant boundary. Require a separate design/ADR for multi-tenancy. |
| Reasoning and trade-offs | VRF provides routing isolation, not tenant ownership or quotas. Multi-tenancy would change the data model, API, RBAC, and billing. |
| Dependencies | None for v1; Q-12 security scope independent |
| If unresolved | Wholesale/multi-tenant opportunities may be misrepresented; no architecture impact if limitation is explicit. |
| References | `../02-subsystems/VRF.md` section 1.1; `../06-security/SECURITY_ARCHITECTURE.md` section 3 |

### Q-18 — RADIUS vendor interoperability

| Field | Entry |
|---|---|
| Decision class | HYBRID DECISION |
| Gate status | BLOCKING — G3 |
| Owner | QA/Product |
| Status | OPEN — vendor list and matrix not executed |
| Prior review | Keep (2026-12-03) |
| Question | Which commercial RADIUS implementations must be supported, and what auth/accounting/CoA/DM/failover matrix must pass? |
| Technical finding | `INTEGRATION_TEST_STRATEGY.md` section 4.1 requires FreeRADIUS plus at least two commercial implementations. `SYSTEM_TEST_STRATEGY.md` S-05 requires the same. `RADIUS.md` supports RFC 2865/2866/2868/2869/3579/5176. No vendor names, versions, dictionaries, or results exist. |
| Recommended decision | Product/QA select two commercial vendors from the target market. Execute the matrix for auth, accounting, CoA, DM, failover, and IPv6 attributes. Attach results to G3. Do not release on FreeRADIUS alone. |
| Reasoning and trade-offs | Vendor attribute quirks and CoA/DM behavior vary. A named matrix is the only credible interop claim. |
| Dependencies | Q-29 (IPv6 attributes) |
| If unresolved | Interop failures in deployment; support escalations; G3 cannot close. |
| References | `../09-testing/INTEGRATION_TEST_STRATEGY.md` section 4.1; `../09-testing/SYSTEM_TEST_STRATEGY.md` S-05; `../02-subsystems/RADIUS.md`; `TECHNICAL_RECOMMENDATIONS.md` section 8 |

### Q-19 — IPv6 transition feature decomposition

| Field | Entry |
|---|---|
| Decision class | HYBRID DECISION |
| Gate status | BLOCKING — G3/G4 |
| Owner | Product/IPv6 |
| Status | OPEN — transition subset selected; feature scope not decomposed |
| Prior review | New audit |
| Question | What are the separate requirements, logging, performance, failure behavior, and acceptance criteria for NAT64, DNS64, and 464XLAT? |
| Technical finding | `ADR-0022` selects 464XLAT/NAT64/DNS64 as the transition subset. `IPV6.md` section 6 describes NAT64/DNS64 and states CLAT is outside the vRouter. No separate requirement IDs, logging schema, pool exhaustion behavior, DNS64 failure behavior, or performance targets exist. `CGNAT_LOGGING.md` mentions NAT64 tagging but does not define the schema. |
| Recommended decision | Create feature-level requirements and acceptance records for NAT64, DNS64, and 464XLAT. Define NAT64 logging/accounting, pool exhaustion, DNS64 failure, and 464XLAT end-to-end tests. Keep them separate from native IPv6. |
| Reasoning and trade-offs | Transition features add state, logging, and failure modes. Treating them as part of "IPv6" hides scope and delays native IPv6. Separating them allows independent gating. |
| Dependencies | Q-11 (native core), Q-20 (IPv6 lifecycle), Q-29 (RADIUS IPv6) |
| If unresolved | Transition scope is unestimable; NAT64/DNS64/464XLAT acceptance is ambiguous; logging may be incomplete. |
| References | `../10-decisions/ADR-0022.md`; `../02-subsystems/IPV6.md` section 6; `../07-compliance/CGNAT_LOGGING.md` section 3; `TECHNICAL_RECOMMENDATIONS.md` section 2.2 |

### Q-20 — IPv6 subscriber lifecycle, ND/RA and PD scale

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G3 |
| Owner | IPv6/Subscriber |
| Status | PROPOSED — coverage exists; scale/attack matrix missing |
| Prior review | New audit |
| Question | What conformance and scale evidence is required for IPv6 ND/RA/DAD, IPv6CP, DHCPv6/PD, dual-stack session lifecycle, IPv6 ACL/QoS, and per-family accounting? |
| Technical finding | `IPV6.md` covers ND/RA/DAD, dual-stack, routing, ACL/QoS, and failure handling. `PRODUCT_REQUIREMENTS.md` FR-201/202/205/503/504 cover IPv6. `SYSTEM_TEST_STRATEGY.md` S-02/S-03/S-04 cover PPPoE/IPoE/dual-stack. There is no explicit ND/RA scale, DAD conflict, PD exhaustion/renumbering, IPv6 ACL/QoS performance, or per-family accounting-under-load test. |
| Recommended decision | Add an IPv6 conformance and scale suite covering ND/RA/DAD, IPv6CP, DHCPv6 IA_NA/IA_PD, PD pool exhaustion and renumbering, dual-stack partial failure, IPv6 ACL/QoS, and per-family accounting. Gate G3 on the suite. |
| Reasoning and trade-offs | IPv6 control-plane scale and ND behavior fail differently from IPv4. Without a dedicated suite, IPv6 may pass basic tests and fail at 100K sessions. |
| Dependencies | Q-11 (native core), Q-19 (transition), Q-29 (RADIUS IPv6) |
| If unresolved | IPv6 field failures; G3 cannot claim IPv6 readiness. |
| References | `../02-subsystems/IPV6.md`; `../02-subsystems/PPPOE.md`; `../02-subsystems/DHCP.md`; `../00-overview/PRODUCT_REQUIREMENTS.md` FR-201/202/205/503/504; `../09-testing/SYSTEM_TEST_STRATEGY.md` S-02/S-03/S-04 |

### Q-21 — Comprehensive performance benchmark model

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G1/G7 |
| Owner | Performance/QA |
| Status | PROPOSED — expanded matrix required; pps arithmetic corrected, model unapproved |
| Prior review | New audit |
| Question | What complete benchmark matrix is required for unidirectional, bidirectional, aggregate, packet sizes, IMIX, IPv4/IPv6, NAT44, CGNAT, QoS/HQoS, 100K subscribers, and combined workloads? |
| Technical finding | `PERFORMANCE_REQUIREMENTS.md` and `BENCHMARK_PLAN.md` cover packet sizes, IMIX, NAT, QoS, sessions, and soak, but not the full separation required by the audit. Before this audit, the pps targets for 128 B through 9000 B were not consistent with 100G line-rate arithmetic (128 B was 74.4 instead of 84.46; 1500 B was 6.35 instead of 8.22); both tables were corrected. DPDK reference reports show 64 B 2 x 100G at 71.88-76.8% line rate, 128 B at 84.75-90.15%, and 256 B+ at line rate on vendor `l3fwd` tests. No vRouter benchmark record exists. |
| Recommended decision | Adopt the P-01..P-16 matrix in `TECHNICAL_RECOMMENDATIONS.md` section 3.3. Keep the corrected pps arithmetic, but do not use it as acceptance criteria until the model is approved and measured. Report per-port, bidirectional, and aggregate separately. |
| Reasoning and trade-offs | A complete matrix costs lab time but prevents ambiguous claims. Combined workloads will be lower than bare L3; that must be measured, not inferred. |
| Dependencies | Q-06 (definition), Q-07 (64 B), Q-22 (hardware) |
| If unresolved | Performance acceptance is invalid; marketing claims are unsupported; G1/G7 cannot close. |
| References | `../05-performance/PERFORMANCE_REQUIREMENTS.md`; `../05-performance/BENCHMARK_PLAN.md`; `../09-testing/PERFORMANCE_TEST_STRATEGY.md`; `TECHNICAL_RECOMMENDATIONS.md` section 3 |

### Q-22 — Exact R640 BOM, PCIe, NUMA and memory population

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G0 |
| Owner | Platform |
| Status | APPROVED AS NO-BOM-CLAIM — no exact BOM asserted; signed BOM waived W-02; 2 x 100G defined per profile |
| Owner decision | Approved by Ahsan (project owner and architecture owner) on 2026-12-05 as a no-BOM-claim only. No exact CPU SKU, DIMM population, server BOM or PCIe/NUMA map is asserted. Evidence: [G0_CLOSURE_PLAN.md](../11-implementation/G0_CLOSURE_PLAN.md) section 7; waiver W-02. |
| Prior review | New audit |
| Question | What exact R640 BOM, PCIe slot/riser map, CPU, DIMM population, NIC count/ports, and NUMA layout define each supported configuration? |
| Technical finding | R640 has up to 3 PCIe Gen3 x16 slots, 6 memory channels per CPU, 24 DIMMs, and 48 PCIe 3.0 lanes per CPU. Before this audit, the repository said "2 x Intel Xeon Gold 8280" at 2.4 GHz; 8280 is Xeon Platinum at 2.7 GHz, and the reference docs were corrected. "128 GB, 6 channels per socket" is not a valid population with standard DIMMs; 8 x 16 GB gives 128 GB at 4 channels/socket, while 12 x 16 GB gives 192 GB at 6 channels/socket. "2 x 100G" is ambiguous between two single-port NICs and one dual-port NIC. A single Gen3 x16 slot cannot carry two 100G ports at full bidirectional rate; it can carry one 100G full-duplex port or a 200G aggregate (100G in + 100G out). |
| Recorded decision | Record a no-BOM-claim: no exact server BOM, CPU SKU, DIMM population or PCIe/NUMA map is asserted. "2 x 100G" is defined per profile: the reference 100G ingress + 100G egress profile uses one dual-port 100G NIC in a CPU-local Gen3 x16 slot (candidate); two ports at full bidirectional 100G each is a separate profile requiring two slots and two CPU-local placements. The signed BOM is waived W-02 until G1. |
| Reasoning and trade-offs | PCIe and NUMA placement determine achievable throughput. A dual-port NIC in one slot and two single-port NICs across two CPUs have different bandwidth and locality. Memory channels affect packet-processing performance. |
| Dependencies | Q-08 (NIC), Q-14 (sizing), Q-30 (firmware) |
| If unresolved | Performance targets may be unachievable on the chosen BOM; NUMA bottlenecks; misleading benchmark results. |
| References | `../05-performance/PERFORMANCE_REQUIREMENTS.md` section 2; `../01-architecture/HARDWARE_ABSTRACTION.md` sections 2-8.1; `../05-performance/CPU_BUDGET.md`; `../05-performance/MEMORY_BUDGET.md`; `TECHNICAL_RECOMMENDATIONS.md` section 4 |

### Q-23 — Event pipeline option comparison and selection (ADR-0025)

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G0 |
| Owner | Architecture |
| Status | APPROVED — ADR-0025 shared with Q-10; comparison waived W-01 |
| Owner decision | Approved by Ahsan (project owner and architecture owner) on 2026-12-05. Evidence: [G0_CLOSURE_PLAN.md](../11-implementation/G0_CLOSURE_PLAN.md) section 8; [ADR-0025](../10-decisions/ADR-0025.md); waiver W-01. |
| Prior review | New audit |
| Question | Which event pipeline option wins on throughput, durability, backpressure, recovery, CPU/RAM, and operational complexity: native bounded queues, WAL, async persistence, Kafka, Redpanda, or external DB? |
| Technical finding | `ADR-0015` listed the options; `ADR-0025` records the shared Q-10/Q-23 decision. No measured comparison exists; it is waived W-01. `CGNAT_LOGGING.md` defines ring -> collector -> broker -> ClickHouse and a disk spool. `MEMORY_BUDGET.md` budgets 8 GB for the broker. No sync DB/broker write is allowed in the fast path. |
| Recorded decision | ADR-0025 records the shared Q-10/Q-23 decision: WAL mandatory, broker optional, WAL + direct ClickHouse default. The measured comparison is waived W-01 until G4; a broker cannot be enabled before it is complete. |
| Reasoning and trade-offs | A broker adds durability and replay but also operations and license risk. WAL plus direct sink is simpler but must prove replay and recovery. Native queues alone lose data on crash. |
| Dependencies | Q-02 (per-flow volume), Q-10 (buffer technology) |
| If unresolved | G0 cannot select the pipeline; capacity and operations plans remain speculative. |
| References | `../10-decisions/ADR-0014.md`; `../10-decisions/ADR-0015.md`; `../07-compliance/CGNAT_LOGGING.md`; `../05-performance/MEMORY_BUDGET.md` section 7; `TECHNICAL_RECOMMENDATIONS.md` section 5 |

### Q-24 — HA state ownership, recovery and future sync interfaces (ADR-0026)

| Field | Entry |
|---|---|
| Decision class | HYBRID DECISION |
| Gate status | BLOCKING — G0 for state model; POST-GA for HA feature |
| Owner | Architecture/Product |
| Status | APPROVED — state matrix, failure domains and future interfaces accepted (2026-12-05); ADR-0026 |
| Owner decision | Approved by Ahsan (project owner and architecture owner) on 2026-12-05. Evidence: [G0_CLOSURE_PLAN.md](../11-implementation/G0_CLOSURE_PLAN.md) section 9; [ADR-0026](../10-decisions/ADR-0026.md). |
| Prior review | New audit |
| Question | Who owns each state class, how is it persisted and recovered, what are the failure domains, and what versioned interfaces will future HA use? |
| Technical finding | `ADR-0021` lists state classes and future sync principles. `ADR-0007` defines subscriber ownership/checkpointing. `PROCESS_ARCHITECTURE.md` defines restart and upgrade. `ADR-0026` now records the complete state ownership/persistence/recovery matrix, failure domains and versioned future interfaces; RPO/RTO remain TBD. |
| Recorded decision | ADR-0026 records the state ownership/persistence matrix, failure domains and versioned future interfaces. v1 remains single-node; no HA, failover or RPO/RTO claim; any HA implementation requires a new accepted ADR. |
| Reasoning and trade-offs | Single-node v1 is acceptable only if state ownership and recovery are explicit. Without this, future HA requires invasive changes. |
| Dependencies | Q-05 (HA posture), Q-15 (upgrade), Q-16 (backup) |
| If unresolved | Future HA cost/risk; recovery behavior unclear; no defensible RPO/RTO. |
| References | `../10-decisions/ADR-0021.md`; `../10-decisions/ADR-0007.md`; `../01-architecture/PROCESS_ARCHITECTURE.md`; `TECHNICAL_RECOMMENDATIONS.md` section 6 |

### Q-25 — PTA time synchronization accuracy and timestamp format

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | BLOCKING — G6 |
| Owner | Legal/Compliance + SRE |
| Status | OPEN — NTP/UTC is technical default; legal accuracy unknown |
| Prior review | New audit |
| Question | What time-synchronization accuracy, timestamp format, timezone handling, and clock-skew evidence does the regulator require? |
| Technical finding | `PTA_REQUIREMENTS.md` section 8.3 lists time accuracy and timestamp format as open. `PRODUCT_REQUIREMENTS.md` FR-511 requires NTP and UTC timestamps. `CGNAT_LOGGING.md` section 2 defines `event_time`, `observed_time`, and clock-skew monitoring. No legal accuracy target exists. |
| Recommended decision | Legal/Compliance specify the accuracy and format. Engineering provides NTP, UTC storage, RFC 3339 export, monotonic sequence, and skew alarms. Do not claim compliance until approved. |
| Reasoning and trade-offs | Timestamp accuracy affects admissibility and correlation. Stricter accuracy may require redundant time sources and monitoring. |
| Dependencies | Q-01 (retention), Q-26 (metadata) |
| If unresolved | Log timestamps may be challenged; compliance claim blocked. |
| References | `../07-compliance/PTA_REQUIREMENTS.md` section 8.3; `../00-overview/PRODUCT_REQUIREMENTS.md` FR-511; `../07-compliance/CGNAT_LOGGING.md` section 2 |

### Q-26 — Session metadata vs payload retention

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | BLOCKING — G6 |
| Owner | Legal/Compliance |
| Status | OPEN — metadata-only is the default, not a legal decision |
| Prior review | New audit |
| Question | Is session metadata sufficient, or does the regulator require payload capture or additional session metadata? |
| Technical finding | `PTA_REQUIREMENTS.md` section 5 says no payload capture unless explicitly authorized and audited; section 8.6 lists metadata vs payload as open. `CGNAT_LOGGING.md` schema is metadata-only. No legal requirement for payload exists. |
| Recommended decision | Keep metadata-only as the default. Legal must specify whether payload or extra metadata is required. If required, design a separate controlled capability with storage, access, and audit. Do not capture payload silently. |
| Reasoning and trade-offs | Payload capture raises privacy, storage, and legal risk. Metadata may be sufficient for NAT/session traceability. |
| Dependencies | Q-01 (retention), Q-03 (lawful access), Q-27 (legal hold) |
| If unresolved | Compliance gap or overcollection; storage plan may be wrong. |
| References | `../07-compliance/PTA_REQUIREMENTS.md` sections 5 and 8.6; `../07-compliance/CGNAT_LOGGING.md` section 2 |

### Q-27 — Legal hold authority and duration

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | BLOCKING — G6 |
| Owner | Legal/Compliance |
| Status | OPEN — implementation exists; authority/duration not approved |
| Prior review | New audit |
| Question | Who may place, extend, and release a legal hold, for how long, and with what evidence? |
| Technical finding | `RETENTION_POLICY.md` section 6 defines `compliance` and `admin` with approval, audited hold/release, and visibility. Section 9 lists legal hold duration and release authority as open. `PTA_REQUIREMENTS.md` section 8.4 covers lawful access but not hold authority. |
| Recommended decision | Legal/Compliance define authority, duration, release, and evidence. Product enforces hold before deletion and audits every action. |
| Reasoning and trade-offs | An incorrect release destroys evidence; an indefinite hold increases privacy and cost. Dual control reduces abuse. |
| Dependencies | Q-01 (retention), Q-03 (lawful access), Q-16 (backup) |
| If unresolved | Premature deletion or over-retention; audit finding. |
| References | `../07-compliance/RETENTION_POLICY.md` sections 6 and 9; `../07-compliance/PTA_REQUIREMENTS.md` section 8.4 |

### Q-28 — Breach notification and penalties

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | POST-GA |
| Owner | Legal/Compliance |
| Status | DEFERRED — no v1 architecture dependency |
| Prior review | New audit |
| Question | What breach-notification timeline, regulator contact, evidence preservation, and penalty exposure apply? |
| Technical finding | `PTA_REQUIREMENTS.md` section 8.7 lists penalties and breach notification as open. No incident-response or notification procedure exists in the repository. |
| Recommended decision | Legal/Compliance own the procedure. Document incident response and evidence preservation. Do not make a product compliance claim. Revisit post-GA unless a contract requires it earlier. |
| Reasoning and trade-offs | This is an operational/legal obligation, not a forwarding feature. It still affects audit and retention design. |
| Dependencies | Q-01 (retention), Q-04 (residency) |
| If unresolved | Regulatory exposure; no v1 architecture impact. |
| References | `../07-compliance/PTA_REQUIREMENTS.md` section 8.7 |

### Q-29 — RADIUS IPv6 attributes and accounting

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G3 |
| Owner | Subscriber/AAA |
| Status | PROPOSED — attributes exist; test matrix incomplete |
| Prior review | New audit |
| Question | Which RADIUS IPv6 attributes and accounting behaviors must be tested for IPv6-only and dual-stack subscribers? |
| Technical finding | `RADIUS.md` supports `Framed-IPv6-Prefix`, `Delegated-IPv6-Prefix`, `NAS-IPv6-Address`, and IPv6 accounting. `PRODUCT_REQUIREMENTS.md` FR-203/205 cover auth/accounting and DHCPv6/PD. `INTEGRATION_TEST_STRATEGY.md` section 4.1 requires a vendor matrix but does not list IPv6 attribute cases. |
| Recommended decision | Add IPv6 attributes, PD, IPv6-only/dual-stack, interim accounting, CoA/DM, and failover to the RADIUS matrix. Test against FreeRADIUS and two commercial vendors. |
| Reasoning and trade-offs | IPv6 attribute handling and accounting differ across vendors. A generic auth test is insufficient. |
| Dependencies | Q-11 (IPv6 core), Q-18 (vendor matrix), Q-20 (IPv6 lifecycle) |
| If unresolved | IPv6 subscribers may authenticate but fail accounting/PD; G3 cannot claim IPv6 readiness. |
| References | `../02-subsystems/RADIUS.md` sections 3 and 5; `../00-overview/PRODUCT_REQUIREMENTS.md` FR-203/205; `../09-testing/INTEGRATION_TEST_STRATEGY.md` section 4.1; `TECHNICAL_RECOMMENDATIONS.md` section 8 |

### Q-30 — DPDK/VPP/NIC firmware support and upgrade policy

| Field | Entry |
|---|---|
| Decision class | ENGINEERING DECISION |
| Gate status | BLOCKING — G7; G0 records approach only |
| Owner | Platform/Security |
| Status | OPEN — G7 decision; exact-SKU candidate matrix published; validated tuple and patch policy remain open |
| Owner decision | Reclassified from G0/G7 to G7 by Ahsan on 2026-12-05. G0 records the candidate matrix and hwprobe tuple model as the approach; the validated tuple and patch/upgrade policy remain OPEN for G7. Evidence: [G0_CLOSURE_PLAN.md](../11-implementation/G0_CLOSURE_PLAN.md) section 8. |
| Prior review | New audit |
| Question | Which DPDK, VPP, kernel driver, and NIC firmware combinations are validated, and what is the upgrade/patch policy? |
| Technical finding | `NIC_QUALIFICATION_MATRIX.md` now lists exact candidate SKUs and uses DPDK 26.11 PMD documentation as a current reference. No VPP/DPDK product pair is pinned; no exact adapter/host/firmware/driver/optics tuple has passed vRouter hardware tests. `SECURITY_ARCHITECTURE.md` section 9 requires SBOM/CVE monitoring. |
| Recorded approach | Use the exact-SKU matrix and hwprobe tuple model as the G0 approach. DPDK 26.11 PMD documentation is a current candidate reference, not an approved product pin. At G7, select a VPP/DPDK compatible release pair; record kernel/RDMA driver, firmware/NVM/DDP, PMD and VPP version for every supported row; define patch/upgrade cadence and rollback tests; reject unsupported combinations. |
| Reasoning and trade-offs | Firmware/driver drift can break offloads or cause instability. A pinned matrix is safer but needs maintenance. |
| Dependencies | Q-08 (NIC), Q-22 (BOM) |
| If unresolved | Instability, CVE exposure, unsupported deployments. |
| References | `../01-architecture/HARDWARE_ABSTRACTION.md`; `../01-architecture/NIC_QUALIFICATION_MATRIX.md`; `../01-architecture/HWPROBE_IMPLEMENTATION_SPEC.md`; `../06-security/SECURITY_ARCHITECTURE.md` section 9; `../05-performance/PERFORMANCE_REQUIREMENTS.md` section 2; `TECHNICAL_RECOMMENDATIONS.md` section 4 |

## 6. Owner approval queue

Only the following questions require an explicit owner decision before their gate. Engineering
recommendations for the others are in `TECHNICAL_RECOMMENDATIONS.md`.

| Owner | Questions requiring approval |
|---|---|
| Legal/Compliance | Q-01, Q-04, Q-25, Q-26, Q-27, Q-28 |
| Product | Q-13, Q-17, Q-32, Q-33, Q-34, Q-37 |
| Legal/Compliance + Performance + Product | Q-02 |
| Product/Architecture | Q-39 |
| Platform | Q-09 |
| SRE + Product | Q-15 |
| SRE + Legal/Compliance | Q-16 |
| QA + Product | Q-18 |
| Product + IPv6 | Q-19 |
| Product/Platform | Q-31 (exact SKU/BOM; 2 x 14 topology confirmed) |
| Product/Performance | Q-32 |
| Product/Subscriber | Q-33 |
| Product/Routing | Q-34 |
| Product/Security | Q-36 |
| Product/QoS | Q-37 |
| Platform | Q-38 |
| Product/Architecture/Security/QoS | Q-39 |

Q-03 and Q-28 are deferred. They require owner approval only if a legal mandate or contract applies
before release.

## 7. Decision log

Q-05, Q-11 and Q-12 are resolved by accepted ADRs (ADR-0021/ADR-0026, ADR-0022 and ADR-0023). Q-40's
named RADIUS group design is approved by project-owner direction on 2026-12-04; contract validation is
a separate engineering evidence item. Q-35 is the same stateful-firewall scope question and is resolved
by ADR-0023. Q-31's 2 x 14 physical-core topology and Q-32's desired CPU objectives are owner-confirmed
inputs, but their hardware/performance feasibility is not established. Recommended defaults for all
remaining questions are consolidated in `DECISION_CLOSURE_PLAN.md`.

The 2026-12-05 owner decisions record Q-05, Q-08, Q-10, Q-14, Q-22, Q-23 and Q-24. Q-10 and Q-23 share
ADR-0025; Q-05 and Q-24 share ADR-0026. Q-08 is approved only as a candidate manifest, with reference
adapters TBD by Platform and NIC-Q evidence waived W-03. Q-22 is approved as a no-BOM-claim, with the
signed BOM waived W-02. Q-14 approves the study plan and the no-minimum statement, with results waived
W-04. The Q-10/Q-23 measured comparison is waived W-01. Q-30 is reclassified to G7 and remains `OPEN`.
No other question is approved. The waivers are recorded in
`../11-implementation/G0_CLOSURE_PLAN.md` section 11; a question is not approved merely because a
recommendation was documented.

## Appendix A — Prior review record (2026-12-03, retained)

The previous review classified the original 18 questions as follows. This is retained as history; it is
not an approval record.

| Decision | Count | IDs |
|---|---:|---|
| Keep | 7 | Q-01, Q-03, Q-04, Q-12, Q-13, Q-17, Q-18 |
| Revise | 9 | Q-02, Q-05, Q-06, Q-07, Q-08, Q-10, Q-14, Q-15, Q-16 |
| Change | 2 | Q-09, Q-11 |

## Related documents

- `TECHNICAL_RECOMMENDATIONS.md` (VROUTER-VAL-004)
- `DECISION_CLOSURE_PLAN.md` (VROUTER-VAL-005)
- `DOCUMENTATION_VALIDATION.md`, `COMPLETENESS_MATRIX.md`
- `../10-decisions/ADR_INDEX.md`
- `../11-implementation/ACCEPTANCE_GATES.md`, `../11-implementation/IMPLEMENTATION_ROADMAP.md`
- `../11-implementation/G0_CLOSURE_PLAN.md` (VROUTER-IM-007) — G0 decision record and waiver register (W-01..W-04)

---

## 7. New owner decisions added 2026-12-04

| ID | Question | Class | Owner | Blocking |
|---|---|---|---|---|
| Q-31 | Which exact CPU SKU and platform BOM implement the confirmed 28-physical-core profile (2 sockets x 14 physical cores)? | OWNER | Product/Platform | Yes |
| Q-32 | Are <=10% sustained and <=25% peak total-server CPU objectives accepted for the full 100K-session, 40G-in + 40G-out workload, subject to packet-size feasibility gates? | OWNER | Product/Performance | Yes |
| Q-33 | What is the required behavior for missing, duplicate or unknown RADIUS Filter-Id values? | OWNER | Product/Subscriber | Yes |
| Q-34 | Is ASN-origin classification required for v1, and what MOAS/anycast/unknown-origin behavior is acceptable? | OWNER | Product/Routing | Yes |
| Q-35 | Which stateful firewall scope is selected: stateless-only v1, scoped stateful v1, or optional module? | OWNER | Product/Security | Resolved by ADR-0023: stateless ACL only v1 |
| Q-36 | What concurrent firewall-flow capacity and new-connection rate are required in addition to 100K subscribers? | OWNER | Product/Performance | Yes |
| Q-37 | Is ingress shaping/queueing required in addition to UP ingress policing and DOWN egress HQoS? | OWNER | Product/QoS | Yes |

Q-31 is partially resolved: the owner confirmed 2 sockets x 14 physical cores (28 total). Exact CPU SKU,
RAM/DIMM population, SMT policy, BIOS/NUMA mode and NIC/PCIe placement remain open. Q-32's desired CPU
objectives are confirmed as owner targets, but remain aspirational and unverified. Q-33 through Q-39 have
recommended engineering baselines in DECISION_CLOSURE_PLAN.md; they are not approved until the relevant
owners ratify them. Q-35 is resolved by accepted ADR-0023: stateless ACL only in v1; ADR-0024 remains
unapproved and stateful firewall remains excluded.


### Q-38 — Compact appliance NIC-to-socket and PCIe topology

| Field | Entry |
|---|---|
| Decision class | ENGINEERING / PLATFORM INPUT |
| Gate status | BLOCKING — G0/G1 |
| Owner | Platform |
| Status | OPEN — CPU topology confirmed; NIC topology unknown |
| Question | Which NIC models/ports are installed on which PCIe slots, root complexes and NUMA nodes, and can the selected layout sustain 40G ingress + 40G egress without remote-DMA or PCIe bottlenecks? |
| Technical finding | CPU topology is 2 sockets x 14 physical cores. NIC count, port speed, PCIe generation/width and port locality are not yet confirmed. |
| Recommended decision | Publish a per-port PCIe/NUMA map and validate PCIe payload bandwidth, DMA locality, RSS queues and per-socket memory bandwidth before finalizing worker affinity. |
| If unresolved | A 28-core CPU allocation may look balanced while NIC I/O is bottlenecked on one socket or PCIe link. |
| References | HARDWARE_ABSTRACTION.md; NUMA_DESIGN.md; CPU_BUDGET.md |


### Q-39 — Cross-domain policy conflict and precedence

| Field | Entry |
|---|---|
| Decision class | OWNER DECISION |
| Gate status | BLOCKING — G3/G4 |
| Owner | Product/Architecture/Security/QoS |
| Status | OPEN — candidate precedence model documented |
| Question | What is the authoritative precedence between global, interface, VRF, subscriber, ASN-derived class, DSCP/PCP and security policies, and may ASN classification override a subscriber class or only act as a fallback/match condition? |
| Technical finding | QoS, Filter-Id, ASN classification, ACL and proposed stateful firewall now have a shared candidate precedence document. The precedence is not yet owner-approved. |
| Recommended decision | Review POLICY_PRECEDENCE.md, approve or revise its safety invariants and classification order, then align product requirements, API/protobuf contracts and test cases. |
| If unresolved | Different subsystems may resolve conflicting policies differently, causing inconsistent QoS or unintended security outcomes. |
| References | ../02-subsystems/POLICY_PRECEDENCE.md; ../02-subsystems/QOS.md; ../02-subsystems/ACL_SECURITY.md; ../02-subsystems/ASN_BASED_TRAFFIC_CLASSIFICATION.md |


### Q-40 — Named RADIUS group schema and VLAN steering

| Field | Entry |
|---|---|
| Decision class | HYBRID DECISION |
| Gate status | CLOSED — DESIGN DECISION; G3 implementation acceptance remains separate |
| Owner | Subscriber/AAA + Architecture + Product |
| Status | APPROVED BY PROJECT OWNER — v1 group model, CLI grammar, REST/gRPC contract and CoA authorization boundary accepted on 2026-12-04 |
| Question | Approve named RADIUS groups where each group directly owns authentication IP/port, accounting IP/port, security references and one or more 802.1Q/QinQ VLAN match definitions? |
| Recommended decision | Adopt `RADIUS_GROUP_STEERING.md` as the canonical model. Match by access attachment plus VLAN tag stack; pin selected group to the subscriber session; keep QoS/HQoS profiles global. No implicit default group; ambiguous mappings fail commit and no-match fails authentication. |
| Open details | Closed for v1 design: exactly one auth and one accounting endpoint per group; IPv4/IPv6 literal addresses only; multiple ordered endpoints and DNS names excluded; attachment-scoped 802.1Q/QinQ selectors; no implicit default; ambiguous mappings reject commit; no-match fails authentication; session group pinned; global Filter-ID namespace; CoA/Disconnect UDP/3799 accepted only from the pinned group's auth endpoint IP using its auth security reference. Formal schema validation is tracked separately. |
| Dependencies | Q-18 RADIUS interoperability; Q-29 IPv6 RADIUS; global Filter-Id policy model; subscriber session state |
| References | `../02-subsystems/RADIUS_GROUP_STEERING.md`; `../02-subsystems/RADIUS.md`; `../01-architecture/DATA_FLOW.md` |
