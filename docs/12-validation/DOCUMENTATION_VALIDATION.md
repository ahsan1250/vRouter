# Documentation Validation

> Document ID: VROUTER-VAL-001 | Version: 0.3.0-audit | Status: Draft for owner review; OpenAPI/protobuf contract gate passed
> Phase: 4 | Last updated: 2026-12-04

## 1. Scope

This report validates the design documentation set: internal consistency, link integrity, contract
syntax, identifier hygiene, and coverage against the product requirements. It does not validate an
implementation, because none exists.

## 2. Method

| Check | Method | Result |
|---|---|---|
| OpenAPI 3.1 syntax/spec | `openapi-spec-validator` in CI | PASS — 47 paths, 52 operations, 44 schemas |
| OpenAPI operation IDs | Static duplicate scan | PASS — 52 unique IDs |
| OpenAPI compatibility | `oasdiff breaking` vs pre-expansion baseline and immediate change base | PASS — no breaking changes |
| Protobuf syntax | `protoc` compile with imports and descriptor set | PASS — all 14 files compiled |
| Protobuf lint | Buf 1.50.0 `MINIMAL` | PASS — flat directory convention explicitly excepted |
| Protobuf compatibility | Buf `FILE` breaking checks vs pre-expansion baseline and immediate change base | PASS — no breaking changes |
| Document IDs / error codes / relative links | Prior full documentation audit | Prior result: 0 duplicate document IDs, 75/75 error codes registered, 0 broken links; not fully rerun after this contract expansion |
| Requirement traceability | Traceability matrix review | Prior result: 78/78; FR-008 and FR-213..FR-218 have since been added; full recount remains pending |
| Open-question audit | Current decision register | Q-01..Q-40; Q-40 owner-approved, Q-08 vendor/speed envelope confirmed, exact NIC qualification remains open |
| Directory coverage | Prior full documentation audit | Prior result: 12/12 planned sections present; not fully rerun after current updates |

The detailed passing contract run is recorded in section 5.5. Prior-audit figures above are
explicitly labeled as historical where a complete post-expansion rerun has not been performed.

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
| Exact NIC SKU matrix now documents candidates; physical firmware/driver/PMD/VPP/PCIe/NUMA qualification remains incomplete | Deployment risk | Platform | G0 |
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
- `system.proto` and OpenAPI `/system/hardware` expose structured NIC capability records:
  vendor/model/PCI identity, port speed modes, PMD/binding mode, PCIe/NUMA, firmware, queues,
  offloads and qualification status.

**Formal contract validation PASSED** in GitHub Actions run
[47243792336](https://github.com/ahsan1250/vRouter/actions/runs/47243792336), on 2026-12-04:

| Validation | Result |
|---|---|
| OpenAPI 3.1 parser/spec validation | PASS — `vrouter-v1.yaml: OK` |
| Protocol Buffers compiler | PASS — all 14 files compiled; imports included in descriptor set |
| Buf 1.50.0 lint | PASS — `MINIMAL` rules; `PACKAGE_DIRECTORY_MATCH` excepted for the established flat directory |
| Buf breaking vs pre-expansion baseline | PASS — no breaking changes |
| Buf breaking vs immediate change base | PASS — no breaking changes |
| oasdiff vs pre-expansion baseline | PASS — no breaking changes |
| oasdiff vs immediate change base | PASS — no changes detected |

The compatibility baseline is `430438f64537ec3541dcfeaed7b3bd2dcc51dca30fa6cc2bddc32c9cb94d67e9`.
This closes the formal OpenAPI/protobuf contract-validation gate for the current RADIUS/NIC
contract expansion. Broader documentation link audits, runtime integration tests, source
implementation and G3 acceptance remain separate and are not implied by this pass.

## 5.6 Owner decisions and qualification boundaries (2026-12-04)

The project owner confirmed the standard PCIe NIC vendor envelope as Intel and NVIDIA/Mellanox
with DPDK-supported 10G, 25G, 40G, 100G, 200G and 400G port-rate classes. This is a candidate
support envelope, not a blanket SKU certification. Exact NIC SKU, firmware/NVM/DDP, kernel/RDMA
driver, PMD, DPDK/VPP release, PCIe negotiated width, NUMA locality, queues, optics and offloads
remain subject to per-SKU qualification. 400G is a NVIDIA/Mellanox candidate class; Intel E830 is
a 200G candidate family. Q-08's vendor/speed envelope is confirmed; exact SKU qualification remains
a Platform G0 blocker. Q-38 remains open until the actual compact server/NIC/PCIe/NUMA map is known.

Q-40's named RADIUS group v1 design approval was recorded by project-owner direction on 2026-12-04,
and its OpenAPI/protobuf contract gate passed in CI run 47243792336. The approved design fixes one
auth and one accounting endpoint per group, IP-literal endpoints, attachment-scoped 802.1Q/QinQ
matches, no implicit default group, session pinning, global Filter-ID semantics, and
auth-endpoint-only CoA/Disconnect authorization. G3 runtime implementation acceptance remains
separate; this approval does not authorize source implementation.


## 5.7 Exact NIC qualification and hardware discovery (2026-12-04)

Added the exact-SKU candidate matrix `NIC_QUALIFICATION_MATRIX.md` and machine-readable
`nic-candidate-matrix.yaml` (8 candidate SKUs: Intel X520-DA2, X710-DA2, XXV710-DA2, XL710-QDA2,
E810-CQDA2, E830-CQDA2; NVIDIA ConnectX-8 C8180 and C8240). None is certified. NIC-Q-001..014
defines mandatory per-SKU evidence. Candidate rows have `allow_dataplane_attach: false`.

Added the Rust `vrouter-hwprobe` implementation specification, two-phase host-preflight/runtime
discovery lifecycle, read-only C `vrouter-hwcap` VPP plugin boundary, signed release-matrix policy,
`hwcaps-v1.schema.json` and a synthetic fail-closed JSON fixture. OpenAPI and protobuf now expose
typed platform/CPU/socket/NUMA/memory/storage data, exact PCI identity, PCIe max/negotiated link,
driver/RDMA/firmware/DDP, per-port link/speed/media/FEC/queue/RSS/offload details, qualification
provenance and hardware inventory events.

**Formal contract and hardware-schema CI PASSED** in GitHub Actions run
[47246677909](https://github.com/ahsan1250/vRouter/actions/runs/47246677909), commit
`4c9feac4a2c4546c0c3af5a49908af34d7586faece87f050f0d32a5097b173fe`:

| Validation | Result |
|---|---|
| OpenAPI 3.1 | PASS — `vrouter-v1.yaml: OK` |
| NIC candidate YAML | PASS — all 8 SKUs validated; none production-approved |
| hwcaps JSON Schema 2020-12 | PASS — schema meta-validation and synthetic fail-closed fixture |
| Protobuf compiler | PASS — all 14 `.proto` files compiled |
| Buf lint | PASS — MINIMAL rules with the documented flat-directory exception |
| Buf breaking compatibility | PASS — pre-expansion baseline and immediate change base |
| oasdiff compatibility | PASS — no breaking changes against pre-expansion baseline; no changes against immediate change base |

Two intermediate CI failures were corrected before this passing run: the candidate manifest now
separates 1GbE fallback modes from the product target speed classes, preserving the existing
adapter-level OpenAPI enum; the synthetic CPU fixture now uses typed socket and NUMA arrays.
The latest contract CI is green.

**Physical qualification remains pending:** no physical NIC has been qualified; no PCI device/subsystem
IDs, exact firmware, driver, optics, PCIe/NUMA tuple or benchmark evidence has been captured from lab
hardware. Full VPP SDK integration, runtime Rust VPP API client, exact tuple promotion and systemd
forwarding-admission gate are also pending. Overall G0 acceptance remains blocked on Q-08 exact
SKU/tuple qualification, Q-22 host BOM and the other blocking owner inputs. Full cross-document
link/ID/traceability audit also remains pending.


## 5.8 Scoped G0 hardware source implementation (2026-12-04)

The project owner explicitly approved G0 for the hardware discovery subsystem. Source implementation
is isolated on branch `g0/hwprobe-hwcap`; `main` has not been modified.

Implemented in the initial source slice:

- Cargo workspace and Rust `vrouter-hwprobe` CLI.
- Linux PCI Ethernet discovery: exact BDF and vendor/device/subsystem IDs, PF/VF relation, kernel
  driver/module version, NUMA and PCIe maximum/current link facts.
- CPU socket/core/logical CPU topology, NUMA CPU/memory/hugepage inventory, DMI platform identity,
  block-device inventory and per-netdev link/speed/port identity.
- Snapshot generation, JSON Schema validation and atomic host-snapshot publication.
- Ed25519 signed support-matrix envelope: exact-byte payload SHA-256, pinned-key signature check,
  strict payload schema validation, duplicate exact-PCI identity rejection and monotonic generation
  anti-rollback protected by a cross-process file lock.
- C DPDK ethdev collector and VPP binary API plugin skeleton. The DPDK collector is compile-checked
  against the runner's DPDK development headers; the VPP glue is not yet built against a pinned VPP SDK.

GitHub Actions run [47327051862](https://github.com/ahsan1250/vRouter/actions/runs/47327051862)
passed the Rust unit/schema tests, real CI-runner sysfs discovery smoke test, rustfmt check, Clippy
and DPDK collector C syntax compile. Cargo.lock is committed to the G0 branch. The implementation is
under draft review in [PR #3](https://github.com/ahsan1250/vRouter/pull/3). This is source-slice
validation, not physical NIC qualification or full G0 acceptance.

**Remaining engineering gates:** VPP/DPDK release pinning and Q-30 decision, runtime VPP binary API
client/reconciliation, ethtool/devlink generic-netlink fields, exact device/firmware/driver/PMD/VPP
tuple promotion, signed-matrix key rotation/revocation, startup admission integration, VPP SDK build,
NIC-Q-001..014 hardware-in-the-loop evidence, and overall G0 exit criteria.



## 5.9 VPP / DPDK engineering release baseline (2026-12-04)

Q-30 is resolved for the reproducible engineering build baseline. The selected pair is FD.io
VPP 26.10 source commit `4acb320269bc4f3533e35c80afedac38853b2f60`, using the DPDK 26.07.0
archive that the pinned VPP build recipe explicitly selects, with SHA-256
`7141a8b5bad9d7d965483ac0d75317ac0c21dcee1d13d373693c655f9e3fabe6`, and rdma-core 64.0.
The VPP release notes confirm the DPDK/rdma-core bump; the exact DPDK checksum is taken from
the VPP source build recipe. The VPP tag object is unsigned; the source commit is pinned, but
tag-signature verification is not claimed.

DPDK 26.11.0 is the current DPDK LTS but is not the version bundled by VPP 26.10. It must not
be substituted independently. A future move requires a compatible VPP release, a new exact
source pin and full requalification. The detailed decision and machine-readable manifest are
`../01-architecture/VPP_DPDK_RELEASE_BASELINE.md` and
`../01-architecture/vpp-dpdk-baseline.yaml`.

This closes the engineering release-pair selection only. It does **not** validate the VPP SDK
plugin build, Rust runtime API client, IOVA/IOMMU/VFIO behavior, target kernel/RDMA driver,
NIC firmware/optics/PCIe/NUMA tuple, or any physical NIC SKU. No adapter is certified and
overall G0 remains open.
