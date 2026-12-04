# Documentation Validation

> Document ID: VROUTER-VAL-001 | Version: 0.2.0-audit | Status: Draft for owner review
> Phase: 4 | Last updated: 2026-12-04

## 1. Scope

This report validates the design documentation set: internal consistency, link integrity, contract
syntax, identifier hygiene, and coverage against the product requirements. It does not validate an
implementation, because none exists.

## 2. Method

| Check | Method | Result |
|---|---|---|
| Markdown links | Resolve every relative link against its file | 0 broken links |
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
| V-12 | "2 x 100G" was ambiguous between two single-port NICs and one dual-port NIC | High | Clarified in performance/hardware text; exact BOM and slot/NUMA map still required; PCIe Gen3 x16 cannot carry two 100G ports at full bidirectional rate |
| V-13 | Redpanda/Kafka were treated as the assumed durable buffer in several docs | Medium | Normalized to broker abstraction; Redpanda remains a candidate, not mandatory |

## 4. Consistency review

| Area | Check | Result |
|---|---|---|
| Service ownership | Each service owns one state set | Pass |
| Data flow | No service reads another's database | Pass |
| API naming | `api.<domain>.<verb>` consistent | Pass |
| Event naming | `<domain>.<object>.<action>` consistent | Pass |
| Error mapping | HTTP/gRPC mapping documented | Pass |
| Performance claims | Targets labeled unverified | Pass |
| Security claims | No compliance claim without legal approval | Pass |
| HA claims | Single-node explicitly stated | Pass |
| Firewall claims | Stateless ACL only, explicit | Pass |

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

## 5.1 Prior review record (retained)

The 2026-12-03 review of the original 18 questions was: 7 Keep, 9 Revise, 2 Change. It is retained as
history in `OPEN_QUESTIONS.md` Appendix A. It is not an approval record.

## 5.2 Open-question audit outcomes (2026-12-03)

The audit expanded the register from 18 to 30 questions. The 12 new questions cover IPv6 transition
decomposition, IPv6 lifecycle/scale, the full benchmark model, exact R640 BOM/PCIe/NUMA, event pipeline
comparison, HA state ownership and sync interfaces, PTA time accuracy, metadata vs payload, legal hold,
breach notification, RADIUS IPv6 attributes, and DPDK/VPP/NIC firmware policy.

No question was converted from a default to an approved decision. The audit found four high-severity
documentation defects (V-09..V-12) and one medium-severity normalization (V-13). No ADR was modified;
potential ADR refinements are listed in `TECHNICAL_RECOMMENDATIONS.md` section 10.1.

## 6. Verdict

The documentation set is internally consistent, contract-valid, and traceable as a **design baseline**.
It is not an approved architecture and it is not sufficient to start G0: Q-05, Q-08, Q-10, Q-14, Q-22,
Q-23, Q-24 and the owner approvals in `OPEN_QUESTIONS.md` section 6 must close first. It is **not**
evidence of a working product, performance, or regulatory compliance.

## 7. Related documents

- `COMPLETENESS_MATRIX.md`, `OPEN_QUESTIONS.md`, `TECHNICAL_RECOMMENDATIONS.md`
- `../11-implementation/TRACEABILITY_MATRIX.md`

---

## 5.3 Supplemental architecture edits (2026-12-04)

The documentation was expanded with a 28-core CPU feasibility target, bidirectional subscriber QoS
and Filter-Id mapping, ASN-origin classification, and a proposed stateful firewall architecture/ADR-0024.
The existing 0.2.0-audit counts above describe the pre-expansion validation run and MUST NOT be read
as validation of these new edits. Automated link, duplicate-ID, OpenAPI/protobuf, traceability and
cross-document consistency checks are pending. ADR-0023 remains authoritative until ADR-0024 is
accepted. No implementation or benchmark evidence was added.


## 5.4 Owner clarification and follow-up validation (2026-12-04)

The compact appliance CPU topology is now confirmed by the owner as **2 sockets x 14 physical cores
per socket = 28 physical cores total**. Q-31 is narrowed to the exact CPU SKU and platform BOM;
Q-38 tracks NIC/PCIe-to-socket locality. Q-39 tracks owner approval of the new cross-domain policy
precedence proposal in POLICY_PRECEDENCE.md. The 56-core (2 x 28) reference platform remains separate.

The following consistency corrections have been documented: socket-aware CPU/NUMA allocation,
compact-profile benchmark separation from the 100G+100G reference profile, the 36-worker hugepage
example restricted to the reference profile, and the 77 GB all-in-one estimate explicitly separated
from the <=64 GB vRouter runtime ceiling. These edits are not an automated validation pass.

**Current validation status:** not re-run after the 2026-12-04 edits. Relative-link resolution,
duplicate document IDs, README document counts, OpenAPI/protobuf consistency, canonical requirement
traceability, and cross-document CPU/QoS/ASN/firewall policy checks, including POLICY_PRECEDENCE.md and Q-39, remain pending. Earlier
zero-error/count results describe the prior audit snapshot only. No source code, implementation or
benchmark evidence was changed.


## 5.5 RADIUS group and NIC API/protobuf contract expansion (2026-12-04)

The named RADIUS group and VLAN steering model is represented in OpenAPI and protobuf:

- OpenAPI: list/get/create/update/delete and endpoint-test operations under `/aaa/radius-groups`;
  schemas cover endpoint/security references, transaction settings, attachment-scoped 802.1Q/QinQ
  selectors, session group pinning and diagnostics.
- Protobuf: `protobuf/aaa.proto` defines `RadiusGroupService`, typed endpoint/security messages,
  VLAN match oneofs, CRUD requests and endpoint diagnostics.
- Subscriber session REST/protobuf models expose the pinned RADIUS group name, ID and generation.
- `system.proto` and OpenAPI `/system/hardware` now expose structured NIC capability records:
  Intel/NVIDIA vendor identity, model/PCI identity, port speed modes, PMD/binding mode,
  PCIe/NUMA, firmware, queues, offloads and qualification state.

**Static structural inspection only; formal validation is not yet passed.** The current OpenAPI text
scan found 47 paths, 52 operations, 44 schemas, 52 unique operation IDs, zero duplicate schema names,
zero unresolved local component references and no invalid JSON Schema `type` keywords in the schema
section. The 14 protobuf files contain 191 message/enum/service declarations, with no duplicate
declarations, no unresolved local imports, balanced braces and all referenced RPC request/response
message names resolved. These checks do not parse YAML with an OpenAPI validator or compile
Protocol Buffers.

A repeatable CI workflow is configured at `.github/workflows/contracts.yml` to run OpenAPI 3.1
validation, compile all 14 protobuf files, Buf lint, protobuf breaking checks and OpenAPI breaking
checks. It compares against the pre-expansion baseline
`430438f64537ec3541dcfeaed7b3bd2dcc51dca30fa6cc2bddc32c9cb94d67e9` and the current push/PR base.

**CI execution status: pending.** GitHub reports the workflow as active but has returned zero workflow
runs and zero check-runs for the attempted push/PR triggers. Do not claim OpenAPI validation,
`protoc` compilation or compatibility checks passed until an authorized Actions run completes green.
If repository policy suppresses app-originated events, a maintainer must manually dispatch the
workflow from GitHub Actions and attach its run URL here. No source code, generated stubs, service
implementation or runtime tests were added.

## 5.6 NIC support envelope and contract-validation automation (2026-12-04)

The project owner confirmed the standard PCIe NIC vendor envelope as Intel and NVIDIA/Mellanox,
with DPDK-supported port-rate classes of 10G, 25G, 40G, 100G, 200G and 400G. This is not a blanket
SKU certification. The exact model, firmware/NVM/DDP, kernel/RDMA driver, PMD, DPDK/VPP release,
PCIe negotiated width, NUMA locality, queues, optics and offloads must pass per-SKU qualification.
400G is a NVIDIA/Mellanox candidate class; Intel E830 is a 200G candidate family. The hardware
capability REST/gRPC contracts now expose structured NIC identity, port speeds, PMD/binding mode,
PCIe/NUMA details and qualification status.

The RADIUS group v1 design approval (Q-40) was explicitly recorded by project-owner direction on
2026-12-04. The v1 design fixes one auth and one accounting endpoint per group, IP-literal endpoints,
attachment-scoped 802.1Q/QinQ matches, no implicit default group, session pinning, global Filter-ID
semantics, and auth-endpoint-only CoA/Disconnect authorization. Formal schema validation is a
separate engineering evidence gate; Q-40 owner approval does not authorize source implementation.

A repeatable workflow was added at `.github/workflows/contracts.yml` with OpenAPI 3.1 parser/validator execution, compilation of all 14 protobuf files with `protoc`, Buf lint and protobuf breaking checks, plus OpenAPI breaking checks. Compatibility is compared against the pre-expansion baseline and the current push/PR base.

**Execution status: configured, not yet observed passing.** The repository's Actions API currently
reports zero runs for this workflow. Therefore OpenAPI validation, protobuf compilation and
compatibility checks must not be marked passed until a workflow run produces green results. The
workflow is intended to run on contract pushes and pull requests; if repository Actions policy or
permissions suppress the run, an authorized maintainer must dispatch/enable it and attach the run
URL to this record.
