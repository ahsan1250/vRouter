# Completeness Matrix

> Document ID: VROUTER-VAL-002 | Version: 0.3.1 | Status: Draft for owner review; G0 decision record and P0 hwprobe hardening reflected
> Phase: 4 | Last updated: 2026-12-05

**Presence of a document is not approval.** This matrix records whether the required design material
exists and whether the evidence behind it is complete. It does not declare the architecture complete.

## 1. Documentation coverage

| Section | Required | Present | Documentation status | Decision/evidence status |
|---|---|---:|---|---|
| 00 Overview | Vision, scope, requirements, glossary | 4 | Present | Scope assumptions open (A-01..A-08) |
| 01 Architecture | System, control plane, dataplane, HAL, process, dependencies, data flow | 7 | Present | HA future interfaces and exact BOM open |
| 02 Subsystems | 23 subsystem designs | 23 | Present | IPv6 transition decomposition and RADIUS IPv6 matrix open |
| 03 Interfaces | API catalog, contracts, internal, events, CLI, REST, gRPC, errors | 8 + OpenAPI + 14 protos | Present | Contracts compile; no implementation evidence |
| 04 Dataplane | Pipeline, memory, RX/TX, queues, NUMA, session, FIB | 7 | Present | Design only; no measurements |
| 05 Performance | Requirements, CPU, memory, benchmark, scaling, extreme CPU optimization | 6 | Present | Partial — pps arithmetic corrected; benchmark model and targets unverified |
| 06 Security | Threat model, architecture, trust boundaries, test plan | 4 | Present | Design only; no penetration test |
| 07 Compliance | PTA, CGNAT logging, audit, retention | 4 | Present | Partial — legal retention, per-flow, residency, hold open |
| 08 Management | CLI, GUI, SNMP, telemetry | 4 | Present | SNMP PEN placeholder; no MIB registration |
| 09 Testing | Unit, integration, system, performance, failure | 5 | Present | Plans only; no test execution |
| 10 Decisions | 20 mandatory + 5 scope ADRs + index | 27 | Present | 25 accepted ADRs (incl. ADR-0025/0026) + proposed ADR-0024; HA/IPv6 transition gaps |
| 11 Implementation | Blueprint, modules, roadmap, risks, traceability, gates, G0 closure plan, hwprobe lab runbook | 8 | Present | G0 passed with waivers W-01..W-04; P0 source authorized and hwprobe hardening implemented |
| 12 Validation | Validation, completeness, open questions, technical recommendations, decision closure plan | 5 | Present | 40 questions; 7 G0 decisions recorded 2026-12-05; Q-30 G7 open; no default approved |

## 2. Coverage by requirement group

| Group | Count | Traced | Status |
|---|---:|---:|---|
| Platform/dataplane | 8 | 8 | Documented; performance unverified |
| Routing | 10 | 10 | Documented; IPv6 scale unverified |
| Subscriber | 17 | 17 | Documented; IPv6 lifecycle matrix incomplete; includes proposed FR-213..FR-218 |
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

## 4. Known omissions (intentional)

- No source code, tests, or build artifacts: this phase is design-only.
- No vendor-specific NIC configuration: requires the support matrix and exact BOM.
- No legal retention values: requires legal input.
- No multi-node HA implementation: deferred by ADR-0021; future interfaces are documented only.
- No stateful firewall design: excluded by ADR-0023 (ADR-0024 proposed, not in scope).
- No MPLS/EVPN/SRv6/GTP: explicit non-requirements.
- No ML/AI: excluded from v1 by A-07.

## 5. Exit condition for this matrix

This matrix is complete only when every BLOCKING question in `OPEN_QUESTIONS.md` has an owner approval
and the corresponding evidence is attached. Until then, the architecture is a reviewed baseline, not an
approved or complete design.

## Related documents

- `OPEN_QUESTIONS.md` (VROUTER-VAL-003)
- `TECHNICAL_RECOMMENDATIONS.md` (VROUTER-VAL-004)
- `DOCUMENTATION_VALIDATION.md` (VROUTER-VAL-001)
