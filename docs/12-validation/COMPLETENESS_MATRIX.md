# Completeness Matrix

> Document ID: VROUTER-VAL-002 | Version: 0.2.1-audit | Status: Draft for owner review
> Phase: 4 | Last updated: 2026-12-03

**Presence of a document is not approval.** This matrix records whether the required design material
exists and whether the evidence behind it is complete. It does not declare the architecture complete.

## 1. Documentation coverage

| Section | Required | Present | Documentation status | Decision/evidence status |
|---|---|---:|---|---|
| 00 Overview | Vision, scope, requirements, glossary | 4 | Present | Scope assumptions open (A-01..A-08) |
| 01 Architecture | System, control plane, dataplane, HAL, process, dependencies, data flow, failure recovery | 8 | Present | HA future interfaces, exact BOM and failure RPO/RTO open |
| 02 Subsystems | 18 subsystem designs | 18 | Present | IPv6 transition decomposition and RADIUS IPv6 matrix open |
| 03 Interfaces | API catalog, contracts, internal, events, CLI, REST, gRPC, errors | 8 + OpenAPI + 13 protos | Present | Contracts compile; no implementation evidence |
| 04 Dataplane | Pipeline, memory, RX/TX, queues, NUMA, session, FIB, VPP capability | 8 | Present | Design only; VPP/DPDK capability gaps and no measurements |
| 05 Performance | Requirements, CPU, memory, benchmark, scaling, resource reconciliation | 6 | Present | Partial — 64/77/96 GB and per-port 100G feasibility unresolved |
| 06 Security | Threat model, architecture, trust boundaries, test plan | 4 | Present | Design only; no penetration test |
| 07 Compliance | PTA, CGNAT logging, audit, retention | 4 | Present | Partial — legal retention, per-flow, residency, hold open |
| 08 Management | CLI, GUI, SNMP, telemetry | 4 | Present | SNMP PEN placeholder; no MIB registration |
| 09 Testing | Unit, integration, system, performance, failure | 5 | Present | Plans only; no test execution |
| 10 Decisions | 20 mandatory + 3 scope ADRs + index | 24 | Present | 23 ADRs; some revised; HA/IPv6 transition gaps |
| 11 Implementation | Blueprint, modules, roadmap, risks, traceability, gates | 6 | Present | G0 blocked by open decisions |
| 12 Validation | Validation, completeness, open questions, technical recommendations, feasibility audit, ADR consistency | 6 | Present | 30 open questions; 0 approved; material feasibility findings open |

## 2. Coverage by requirement group

| Group | Count | Traced | Status |
|---|---:|---:|---|
| Platform/dataplane | 7 | 7 | Documented; performance unverified |
| Routing | 10 | 10 | Documented; IPv6 scale unverified |
| Subscriber | 11 | 11 | Documented; IPv6 lifecycle matrix incomplete |
| NAT/CGNAT | 8 | 8 | Documented; per-flow impact unmeasured |
| QoS | 7 | 7 | Documented; combined workload unmeasured |
| Security/management | 11 | 11 | Documented; SNMP PEN and security test open |
| Compliance | 6 | 6 | Documented; legal inputs open |
| Non-functional | 18 | 18 | Documented; targets unverified |

## 3. Gaps identified by the 2026-12-03 audit

| ID | Gap | Impact | Owner | Gate |
|---|---|---|---|---|
| G-01 | Native IPv6 core is documented, but NAT64/DNS64/464XLAT are not decomposed into separate requirements, logging, performance, and acceptance | Transition scope and compliance unclear | Product/IPv6 | G3/G4 |
| G-02 | IPv6 ND/RA/DAD, DHCPv6/PD scale, per-family accounting, and RADIUS IPv6 attributes lack a dedicated conformance/scale suite | IPv6 field failures | IPv6/Subscriber | G3 |
| G-03 | Performance matrix lacks separate unidirectional, bidirectional, aggregate, IPv4/IPv6, and combined-workload rows | Ambiguous acceptance and claims | Performance/QA | G1/G7 |
| G-04 | Packet-per-second targets for 128 B through 9000 B were inconsistent with 100G line-rate arithmetic | Invalid acceptance criteria; corrected in performance/benchmark docs, Q-21 approval pending | Performance/QA | G1 |
| G-05 | Exact R640 BOM, PCIe slot/riser map, DIMM population, and "2 x 100G" meaning are not defined | PCIe/NUMA bottlenecks and unachievable targets | Platform | G0 |
| G-06 | Reference CPU was mislabeled "Xeon Gold 8280" at 2.4 GHz; 8280 is Platinum at 2.7 GHz | Wrong cycle budget and benchmark baseline; corrected in performance/hardware docs, residual copies to verify | Platform/Performance | G0 |
| G-07 | NIC firmware/driver/DPDK/VPP support matrix is not validated or published | Unsupported hardware and instability | Platform | G0/G7 |
| G-08 | Event pipeline (native/WAL/broker/direct) has no measured comparison; Redpanda remains a candidate | Wrong architecture, license/lock-in risk | Architecture | G0 |
| G-09 | HA state ownership, persistence, recovery, failure domains, and versioned sync interfaces are incomplete | Future HA prohibitively difficult | Architecture/Product | G0/post-GA |
| G-10 | Per-flow vs block/binding logging impact is not measured and legal acceptance is unknown | Compliance and capacity risk | Legal/Performance | G4/G6 |
| G-11 | PTA retention, time accuracy, metadata vs payload, legal hold, and breach notification are not legally approved | No compliance claim | Legal/Compliance | G6/GA |
| G-12 | RADIUS vendor list and matrix are not selected or executed | Interop failures | QA/Product | G3 |
| G-13 | SNMP enterprise number is an unregistered placeholder | MIB distribution invalid | Platform | G6 |
| G-14 | Upgrade/rollback and backup RPO/RTO lack drill evidence | SLA and data-loss risk | SRE | G6/G8 |
| G-15 | No benchmark records, implementation, or test evidence exist | No performance or product claim | Eng/QA | G1+ |
| G-16 | 64 GB is a runtime-only target but is used as if it could host the 77 GB all-in-one stack; 77 GB is a floor and summed peaks reach ~105 GB | Wrong appliance sizing; 96 GB ceiling unsafe at peak | Platform/Performance | G0/G1 |
| G-17 | 36-worker model is valid only for 56-core 8280/8276; a single 100G port at 64 B cannot be served by 18 local workers at the 290-cycle budget | Per-port 100G target and NUMA-local rule conflict | Platform/Performance | G0/G1 |
| G-18 | Failure recovery lacked a full matrix and RPO/RTO; `SYSTEM_ARCHITECTURE` overstates no-reauth recovery | Recovery and SLA promises inconsistent | Architecture/SRE | G0/G6 |
| G-19 | 200 Gbps definitions, stale pps warning, and the 8.3 Mpps per-queue claim conflict with the 4.13 Mpps budget | Ambiguous acceptance criteria | Performance/QA | G1/G7 |
| G-20 | VPP/DPDK capability assumptions are not separated from custom BNG work | Schedule and custom-plugin effort underestimated | Dataplane/Architecture | G0/G7 |
| G-21 | ADR-0021/Q-05 and ADR-0022/Q-11 disagree on approval status; Q-10/Q-23 and Q-18/Q-29 are circular | G0/G3 cannot close cleanly; decision sequencing unclear | Product/Architecture | G0/G3 |
| G-22 | PCIe Gen3 x16 is ~126 Gbps; one slot cannot carry a 100G full-duplex port or a 200G aggregate; 2 x 100G full duplex needs four Gen3 x16 slots or two Gen4 x16 | Reference R640 cannot measure the 400G stretch target; 200G aggregate needs two x16 slots | Platform | G0/G1 |

## 4. Known omissions (intentional)

- No source code, tests, or build artifacts: this phase is design-only.
- No vendor-specific NIC configuration: requires the support matrix and exact BOM.
- No legal retention values: requires legal input.
- No multi-node HA implementation: deferred by ADR-0021; future interfaces are documented only.
- No stateful firewall design: excluded by ADR-0023.
- No MPLS/EVPN/SRv6/GTP: explicit non-requirements.
- No ML/AI: excluded from v1 by A-07.

## 5. Exit condition for this matrix

This matrix is complete only when every BLOCKING question in `OPEN_QUESTIONS.md` has an owner approval
and the corresponding evidence is attached. Until then, the architecture is a reviewed baseline, not an
approved or complete design.

## Related documents

- `OPEN_QUESTIONS.md` (VROUTER-VAL-003)
- `TECHNICAL_RECOMMENDATIONS.md` (VROUTER-VAL-004)
- `CROSS_DOCUMENT_FEASIBILITY_AUDIT.md` (VROUTER-VAL-005)
- `ADR_CONSISTENCY_REPORT.md` (VROUTER-VAL-006)
- `DOCUMENTATION_VALIDATION.md` (VROUTER-VAL-001)
- `../05-performance/RESOURCE_RECONCILIATION.md` (VROUTER-PF-006)
- `../01-architecture/FAILURE_RECOVERY_MATRIX.md` (VROUTER-AR-008)
- `../04-dataplane/VPP_CAPABILITY_GAP_MATRIX.md` (VROUTER-DP-008)
