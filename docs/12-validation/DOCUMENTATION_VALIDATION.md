# Documentation Validation

> Document ID: VROUTER-VAL-001 | Version: 0.2.1-audit | Status: Draft for owner review
> Phase: 4 | Last updated: 2026-12-03

## 1. Scope

This report validates the design documentation set: internal consistency, link integrity, contract
syntax, identifier hygiene, and coverage against the product requirements. It does not validate an
implementation, because none exists.

## 2. Method

| Check | Method | Result |
|---|---|---|
| Markdown links | Resolve every relative link against its file | 0 broken links |
| Markdown tables | Header/separator and row width check | 0 issues |
| Open-question summary | Compare detailed entries to summary rows | 30 detailed, 30 summary rows |
| Document IDs | Extract `Document ID` and detect duplicates | 0 duplicates |
| Error codes | Extract `VR-*` codes, compare to registry | 75 used, 75 registered, 0 unknown |
| Protobuf syntax | Compile all 13 files with `grpc_tools.protoc` | 0 errors, 0 warnings |
| OpenAPI syntax | Parse YAML, count paths/operations/schemas | 44 paths, 46 operations, 29 schemas |
| Operation IDs | Detect duplicate `operationId` | 0 duplicates |
| ADR coverage | Verify 20 mandatory + scope ADRs | 23 ADRs + index present |
| Requirement traceability | Map FR/NFR to design/API/test | 78/78 traced at document level |
| Directory coverage | Compare planned sections to present docs | 12/12 sections present |
| Open-question audit | Classify every question against scope, ADRs, performance, hardware, tests and legal inputs | 30 questions: 18 retained, 12 new; 0 approved defaults |

## 3. Findings and corrections

| ID | Finding | Severity | Resolution |
|---|---|---|---|
| V-01 | `config.proto` used `Timestamp` without import | High | Import added; recompiled clean |
| V-02 | `dataplane.proto` missing `Empty` and `qos.proto` imports | High | Imports added |
| V-03 | `events.proto` missing `config.proto` import | High | Import added |
| V-04 | `system.proto` missing `Empty` import | High | Import added |
| V-05 | Unused proto imports produced warnings | Low | Removed; zero-warning build |
| V-06 | Error codes in subsystem docs used inconsistent ranges | Medium | Normalized to registry domains |
| V-07 | Stray scratch file in `00-overview` | Low | Not present in final tree |
| V-08 | `acl.proto` imported unused `common.proto` | Low | Removed |
| V-09 | Reference platform said "Xeon Gold 8280" at 2.4 GHz | High | Corrected to Xeon Platinum 8280 at 2.7 GHz in performance and hardware docs |
| V-10 | "128 GB, 6 channels per socket" is not a valid standard DIMM population | High | Corrected: exact population required; 8 x 16 GB is 128 GB at 4 channels/socket, 12 x 16 GB is 192 GB at 6 channels/socket |
| V-11 | Performance pps targets for 128 B through 9000 B were inconsistent with 100G line-rate arithmetic | High | Corrected in `PERFORMANCE_REQUIREMENTS.md` and `BENCHMARK_PLAN.md`; values remain unverified until Q-21 approval |
| V-12 | "2 x 100G" was ambiguous between two single-port NICs and one dual-port NIC | High | Clarified in performance/hardware text; exact BOM and slot/NUMA map still required; one Gen3 x16 (~126 Gbps) cannot carry a 100G full-duplex port or a 200G aggregate; 2 x 100G full duplex needs four Gen3 x16 slots or two Gen4 x16 |
| V-13 | Redpanda/Kafka were treated as the assumed durable buffer in several docs | Medium | Normalized to broker abstraction; Redpanda remains a candidate, not mandatory |
| V-14 | 64 GB runtime target, 77 GB all-in-one estimate and 96 GB appliance ceiling were used without scope reconciliation | Critical | `RESOURCE_RECONCILIATION.md`: 64 GB is runtime-only; 77 GB is a floor; summed all-in-one peak is ~105 GB |
| V-15 | Process memory limits sum above 77 GB; hugepages are 12 GB in the budget, 16 GB in boot args and 8 GB in hwcaps | High | Limits vs steady state documented; hugepage conflict remains an owner decision |
| V-16 | 36-worker model is valid only for 56-core 8280/8276; one 100G port at 64 B needs ~36 workers, not 18 local workers | Critical | `CROSS_DOCUMENT_FEASIBILITY_AUDIT.md` section 3; per-port target and NUMA-local rule conflict |
| V-17 | Failure recovery matrix and RPO/RTO were incomplete; `SYSTEM_ARCHITECTURE` claims no re-auth after losing all VPP state, while ADR-0021 expects re-auth after node loss | High | `FAILURE_RECOVERY_MATRIX.md` records nine failures; stronger claim qualified |
| V-18 | 200 Gbps definitions, T-08/T-14 duplication, stale pps warning, and 8.3 Mpps per-queue claim conflict with the 4.13 Mpps budget | High | Definitions and packet arithmetic reconciled; stale warning and queue claim remain to correct |
| V-19 | VPP/DPDK capability assumptions were not separated from custom BNG work | High | `VPP_CAPABILITY_GAP_MATRIX.md`; PPPoE/IPoE/PBA/HQoS/ACL/routing gaps recorded |
| V-20 | ADR-0021/Q-05 and ADR-0022/Q-11 disagree on approval status; Q-10/Q-23 and Q-18/Q-29 are circular | High | `ADR_CONSISTENCY_REPORT.md`; owner ratification or ADR reopen required |
| V-21 | `hwcaps` example says 48 physical cores/96 threads for a 2 x 28-core CPU; `RX_TX_ARCHITECTURE` PCIe claim conflicts with the Gen3 lane budget | Medium | Reported; exact BOM and topology discovery remain open; 200G aggregate needs two Gen3 x16 slots |
| V-22 | Per-worker log ring memory (0.7-1.2 GB) is not assigned to a budget line | Medium | Reported in `RESOURCE_RECONCILIATION.md`; must be assigned once to hugepages or log service |

## 4. Consistency review

| Area | Check | Result |
|---|---|---|
| Service ownership | Each service owns one state set | Pass |
| Data flow | No service reads another's database | Pass |
| API naming | `api.<domain>.<verb>` consistent | Pass |
| Event naming | `<domain>.<object>.<action>` consistent | Pass |
| Error mapping | HTTP/gRPC mapping documented | Pass |
| Performance claims | Targets labeled unverified | Partial — pps arithmetic is correct, but per-port 100G and 8.3 Mpps claims conflict (V-16, V-18) |
| Security claims | No compliance claim without legal approval | Pass |
| HA claims | Single-node explicitly stated | Partial — ADR-0021/Q-05 approval conflict and re-auth wording (V-17, V-20) |
| Firewall claims | Stateless ACL only, explicit | Pass |
| Memory scope | 64/77/96 GB used consistently | Fail — V-14, V-15 |
| CPU/NUMA | Worker count and per-port target consistent | Fail — V-16, V-21 |
| Failure recovery | RPO/RTO and re-auth consistent | Fail — V-17 |
| ADR approval | Accepted ADR status matches open questions | Fail — V-20 |

## 5. Residual gaps

| Gap | Impact | Owner | Needed by |
|---|---|---|---|
| No implementation evidence | Cannot claim performance or scale | Eng | G1+ |
| PTA retention, time accuracy, metadata/payload, legal hold and breach notification unknown | Cannot claim compliance | Legal/Compliance | G6/GA |
| Per-flow logging impact not measured | No mandatory/optional decision | Compliance/Performance | G4/G6 |
| NIC validation matrix incomplete | Deployment risk | Platform | G0 |
| Exact R640 BOM, PCIe/NUMA map and DIMM population undefined | Performance may be unachievable | Platform | G0 |
| MIB enterprise number placeholder | SNMP registration incomplete | Platform | G6 |
| Broker license and choice unresolved | Distribution and lock-in risk | Legal/Architecture | G0 |
| Event pipeline comparison not measured | Architecture selection unsupported | Architecture | G0 |
| Multi-node HA absent; future sync interfaces incomplete | SLA limitation and future rework | Product/Architecture | Post-v1 |
| Minimum sizing study not run | No minimum hardware claim | Platform | G0 |
| IPv6 transition features not decomposed | Scope and compliance unclear | Product/IPv6 | G3/G4 |
| IPv6 lifecycle/ND/PD scale suite missing | IPv6 field failures | IPv6/Subscriber | G3 |
| Performance pps arithmetic corrected; benchmark model unapproved | Acceptance criteria still provisional | Performance/QA | G1 |
| RADIUS vendor matrix not executed | Interop failures | QA/Product | G3 |
| Upgrade/backup RPO/RTO and drills incomplete | SLA and data-loss risk | SRE | G6/G8 |
| Benchmark hardware not reserved | Schedule risk | QA | P1 |
| 64/77/96 GB memory scopes unreconciled | Wrong appliance sizing; 96 GB unsafe at peak | Platform/Performance | G0/G1 |
| 36-worker and per-port 100G model unproven | Per-port target may be unachievable with NUMA-local workers | Platform/Performance | G0/G1 |
| Failure RPO/RTO and re-auth behavior not measured | SLA and recovery claims unverified | SRE/Architecture | G1/G6 |
| VPP/DPDK capability gaps not costed | Custom plugin schedule and risk underestimated | Dataplane/Architecture | G0/G7 |
| ADR-0021/Q-05 and ADR-0022/Q-11 approval records conflict | G0/G3 cannot close cleanly | Product/Architecture | G0/G3 |

## 5.1 Prior review record (retained)

The 2026-12-03 review of the original 18 questions was: 7 Keep, 9 Revise, 2 Change. It is retained as
history in `OPEN_QUESTIONS.md` Appendix A. It is not an approval record.

## 5.2 Open-question audit outcomes (2026-12-03)

The audit expanded the register from 18 to 30 questions. The 12 new questions cover IPv6 transition
decomposition, IPv6 lifecycle/scale, the full benchmark model, exact R640 BOM/PCIe/NUMA, event pipeline
comparison, HA state ownership and sync interfaces, PTA time accuracy, metadata vs payload, legal hold,
breach notification, RADIUS IPv6 attributes, and DPDK/VPP/NIC firmware policy.

No question was converted from a default to an approved decision. The VAL-003 audit found four
high-severity documentation defects (V-09..V-12) and one medium-severity normalization (V-13). No ADR
was modified; potential ADR refinements are listed in `TECHNICAL_RECOMMENDATIONS.md` section 10.1.

### 5.3 Phase 4 cross-document feasibility outcomes (2026-12-03)

The Phase 4 review added `CROSS_DOCUMENT_FEASIBILITY_AUDIT.md`, `RESOURCE_RECONCILIATION.md`,
`FAILURE_RECOVERY_MATRIX.md`, `VPP_CAPABILITY_GAP_MATRIX.md` and `ADR_CONSISTENCY_REPORT.md`. It found
material feasibility issues that the VAL-003 audit did not cover:

- 64 GB is a runtime-only target; the 77 GB all-in-one estimate is a floor, and summed process peaks
  reach about 105 GB (V-14, V-15).
- The 36-worker model is valid only for 56-core 8280/8276. A single 100G port at 64 B needs about 36
  workers, not 18 node-local workers (V-16).
- Failure recovery and re-authentication claims were not reconciled with ADR-0021 (V-17).
- 200 Gbps definitions and the 8.3 Mpps per-queue claim conflict with the 4.13 Mpps budget (V-18).
- VPP is not a BRAS; PPPoE, IPoE, PBA, HQoS and subscriber lookup are custom work (V-19).
- ADR-0021/Q-05 and ADR-0022/Q-11 have an approval-record conflict (V-20).

No accepted ADR was changed. The design remains a reviewed baseline, not an approved or complete design.

## 6. Verdict

The documentation set is contract-valid and traceable, but it is **not internally consistent** as an
engineering baseline. The memory, CPU/NUMA, performance-definition, failure-recovery and VPP-capability
findings in section 5.3 must be resolved or explicitly accepted as open risks. It is not an approved
architecture and it is not sufficient to start G0: Q-05, Q-08, Q-10, Q-14, Q-22, Q-23, Q-24 and the
owner approvals in `OPEN_QUESTIONS.md` section 6 must close first. It is **not** evidence of a working
product, performance, or regulatory compliance.

## 7. Related documents

- `COMPLETENESS_MATRIX.md`, `OPEN_QUESTIONS.md`, `TECHNICAL_RECOMMENDATIONS.md`
- `CROSS_DOCUMENT_FEASIBILITY_AUDIT.md`, `ADR_CONSISTENCY_REPORT.md`
- `../05-performance/RESOURCE_RECONCILIATION.md`
- `../01-architecture/FAILURE_RECOVERY_MATRIX.md`
- `../04-dataplane/VPP_CAPABILITY_GAP_MATRIX.md`
- `../11-implementation/TRACEABILITY_MATRIX.md`
