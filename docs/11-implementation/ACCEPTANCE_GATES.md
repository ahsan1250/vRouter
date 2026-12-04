# Acceptance Gates

> Document ID: VROUTER-IM-006 | Version: 0.1.1-draft | Status: Draft for review
> Phase: 3 | Last updated: 2026-12-05

Gates are binary. A gate passes only with evidence attached to the milestone record. Waivers are
time-bound, approved by the architecture owner, and listed in the release notes.

## G0 — Foundations

| Criterion | Evidence |
|---|---|
| Repo builds from clean checkout | CI log |
| Protobuf/OpenAPI compile and lint | `buf`, `spectral` output |
| Contract tests pass | CI report |
| Image boots to login | Boot log |
| Rust hwprobe reports CPU/socket/core/SMT/NUMA and exact PCI/NIC/port inventory | Versioned `hwcaps` dump with source provenance |
| VPP `vrouter-hwcap` plugin reports DPDK-owned NIC runtime capabilities | VPP binary API response matched to sysfs by exact BDF/port |
| NIC validation matrix started for exact X520/XXV710/XL710/E810/E830 and ConnectX-8 SKUs | NIC-Q-001..014 evidence records with PCI IDs, PCIe, firmware/driver/DPDK/VPP, optics, queues, offloads and NUMA fields |
| Candidate/unvalidated/unsupported NICs fail closed | Startup/preflight negative-test logs |
| Minimum sizing study plan approved | Study plan with variables and owners |
| Broker decision record: broker vs native pipeline vs direct durable logging | Decision record |
| Blocking open questions approved: Q-05, Q-08, Q-10, Q-14, Q-22, Q-23, Q-24 | Signed decision register; decision packages and evidence in [G0_CLOSURE_PLAN.md](G0_CLOSURE_PLAN.md) |
| No critical security finding in dependencies | `cargo audit`/`cargo deny` |

## G1 — Dataplane baseline

| Criterion | Evidence |
|---|---|
| 100 Gbps IMIX, zero loss | Benchmark record |
| 64 B forwarding at target | Benchmark record |
| Benchmark model Q-21 approved; pps targets corrected | Approved matrix |
| Per-stage counters complete | Counter inventory |
| Synthetic session install/remove | Test log |
| Worker restart <= 2 s | Failure test |

## G2 — Routing

| Criterion | Evidence |
|---|---|
| 1M routes installed | Route dump |
| 10K-prefix convergence target | Benchmark record |
| VRF isolation | Test report |
| BGP interop with 2 implementations | Interop log |
| Config commit atomic | Commit test |

## G3 — Subscriber

| Criterion | Evidence |
|---|---|
| 100K sessions | Scale report |
| 2K/s setup, 5K/s teardown | Churn report |
| RADIUS auth/accounting/CoA | Protocol trace |
| RADIUS vendor matrix: FreeRADIUS + 2 commercial | Matrix attached |
| IPv6 questions Q-11, Q-19, Q-20, Q-29 approved | Decision register |
| IPv6 conformance/scale suite | Test report |
| Session recovery after CP restart | Failure test |
| Dual-stack and PD | Test report |

## G4 — NAT/CGNAT

| Criterion | Evidence |
|---|---|
| 4M NAT sessions | Scale report |
| RFC 4787/5382/5508 tests | Conformance report |
| PBA/DET44 correctness | Test report |
| Log lookup targets | Query benchmark |
| Q-02 logging mode approved or bounded | Decision register |
| Zero forwarding impact on log outage | Failure test |

## G5 — QoS/HQoS

| Criterion | Evidence |
|---|---|
| 100K x 4 classes | Scale report |
| Shaping within tolerance | Measurement report |
| Parent constrains children | Test report |
| CoA zero-loss | Test report |
| Scheduler overhead <= 15% | Benchmark record |

## G6 — Management/compliance

| Criterion | Evidence |
|---|---|
| CLI command coverage | Coverage matrix |
| OpenAPI contract tests | CI report |
| SNMP walk/trap | Test log |
| IANA PEN obtained, or placeholder limitation documented | Registration record or release note |
| Q-01, Q-04, Q-16, Q-25, Q-26, Q-27 approved | Signed decision register |
| Audit chain verification | Test report |
| Compliance query targets | Benchmark |
| RBAC matrix | Test report |

## G7 — Hardening

| Criterion | Evidence |
|---|---|
| 72 h soak, no leak | Soak report |
| Failure matrix F-01..F-30 | Test report |
| No critical/high security finding | Security report |
| Performance matrix pass/waiver | Benchmark record |
| Chaos suite pass | Chaos report |

## G8 — Release

| Criterion | Evidence |
|---|---|
| Upgrade/rollback <= 10 min (provisional) | Drill record with mechanism and session impact |
| Q-15 upgrade/rollback approved | Signed decision register |
| Docs current | Review sign-off |
| Known limitations published | Release notes |
| SBOM and licenses reviewed | SBOM report |
| Support matrix published | Release doc |

## Sign-off

| Role | Responsibility |
|---|---|
| Architecture owner | Design integrity, waivers |
| QA lead | Test evidence |
| Security lead | Security gate |
| Product owner | Scope and release |
| SRE lead | Operability and upgrade |
