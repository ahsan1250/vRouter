# Implementation Roadmap

> Document ID: VROUTER-IM-003 | Version: 0.2.1 | Status: Draft for review; G0 passed with waivers W-01..W-04; P0 skeleton started
> Phase: 3 | Last updated: 2026-12-05

Durations assume a team of 10-12 engineers (4 dataplane/C, 5 control-plane/Rust, 1 frontend, 1 QA lead,
shared SRE/security) and access to reference hardware. They are planning estimates, not commitments.

## 1. Phase overview

| Phase | Duration | Focus | Exit gate |
|---|---:|---|---|
| P0 Foundations | 6 weeks | Repo, contracts, CI, VPP build, boot | G0 |
| P1 Dataplane baseline | 8 weeks | Interfaces, RSS, counters, session tables | G1 |
| P2 Routing | 10 weeks | Static/connected, VRF, BGP, policy | G2 |
| P3 Subscriber | 12 weeks | PPPoE, IPoE, RADIUS, pools, recovery | G3 |
| P4 NAT/CGNAT | 8 weeks | NAT44, PBA, DET44, logging | G4 |
| P5 QoS/HQoS | 8 weeks | Policing, shaping, hierarchy, CoA | G5 |
| P6 Management/compliance | 8 weeks | GUI, SNMP, audit, retention, export | G6 |
| P7 Hardening | 10 weeks | Soak, chaos, security, performance | G7 |
| P8 Release | 4 weeks | Docs, packaging, RC, sign-off | G8 |

Total: ~74 weeks. P2/P3/P4/P5 overlap where dependencies allow; the table is the critical path.

## 2. P0 Foundations (6 weeks)

Deliverables:

- Cargo workspace, crate skeletons, VPP pinned build, CI pipeline.
- Protobuf/OpenAPI compiled and contract tests running.
- systemd units, hugepages, CPU isolation, Rust `vrouter-hwprobe` and read-only VPP `vrouter-hwcap` plugin.
- Pre-VPP sysfs/netlink inventory and post-VPP DPDK runtime inventory joined by exact PCI BDF.
- Versioned NIC candidate manifest, atomic hwcaps snapshot, fail-closed device admission and fixture tests; signed NIC evidence waived W-03.
- Boot to first packet with a static interface.
- Broker decision record: broker vs native pipeline vs direct durable logging.
- Exact-SKU NIC candidate matrix published; reference adapters TBD by Platform; hardware evidence waived W-03.
- Owner decisions Q-05, Q-08, Q-10, Q-14, Q-22, Q-23 and Q-24 recorded 2026-12-05; G0 passed with
  waivers W-01..W-04. See [G0_CLOSURE_PLAN.md](G0_CLOSURE_PLAN.md) section 11.
- Source authorization: P0 scope only, as defined in `AGENTS.md`.

Exit: G0 decision record — blocking decisions approved or waived per the waiver register. Build, boot,
contract-test and hwprobe evidence remains P0 implementation evidence and is not claimed here.

**2026-12-05 P0 status:** the Rust workspace skeleton, typed protobuf codegen, common/DP/config
boundaries, phase-A sysfs/procfs and opt-in rtnetlink hwprobe, optional ethtool/devlink identity
collectors, signed matrix matching with sequence/expiry/replay/digest and duplicate-identity checks,
atomic legacy-compatible sequence state, schema validation, atomic snapshot, `probe` CLI and
fail-closed admission tests are present. VPP pinned build, `vrouter-hwcap`, pre/post BDF join, systemd
preflight ordering and boot-to-first-packet remain open. No performance or NIC support claim is made; lab evidence collection
is in [HWPROBE_LAB_RUNBOOK.md](HWPROBE_LAB_RUNBOOK.md).

## 3. P1 Dataplane baseline (8 weeks)

- `bng-input`, `bng-subscriber`, `bng-output` skeleton.
- RSS, queue setup, per-worker counters, drop counters.
- Session table install/remove via DPI, no PPPoE yet.
- Telemetry snapshot and CLI `show interfaces`.

Waivers W-02 (signed BOM) and W-03 (NIC-Q/reference tuple) expire at G1.

Exit: G1 — 100 Gbps IMIX with synthetic sessions; counters complete; Q-21 benchmark model approved.

## 4. P2 Routing (10 weeks)

- RIB/FIB shadow, VRF, static/connected, ECMP.
- BGP FSM, attributes, policy, GR.
- CLI/REST/API for routes and peers.
- Convergence and failure tests.

Exit: G2 — 1M routes, 10K-prefix convergence target, VRF isolation.

## 5. P3 Subscriber (12 weeks)

- PPPoE discovery and PPP FSM; PAP/CHAP; IPCP/IPv6CP.
- RADIUS auth/accounting/CoA/DM; failover.
- IPoE DHCPv4/v6/PD; pools; duplicate policy; timers.
- Checkpoint/restore; 100K session ramp.

Waiver W-04 (sizing study results) expires at G3.

Exit: G3 — 100K sessions, 2K/s setup, 5K/s teardown, recovery targets.

## 6. P4 NAT/CGNAT (8 weeks)

- NAT44 basic/NAPT; PBA; DET44; NET44.
- Pool management, exhaustion, alarms.
- Logging pipeline and lookup.
- RFC behavioral tests.

Waiver W-01 (measured pipeline comparison) expires at G4.

Exit: G4 — 4M NAT sessions, zero forwarding impact on log outage, lookup targets.

## 7. P5 QoS/HQoS (8 weeks)

- `bng-hqos` 3-level hierarchy; policing; shaping; DRR/SP.
- CoA atomic swap; per-policy stats.
- 100K x 4 classes.

Exit: G5 — accuracy, latency, zero-loss CoA.

## 8. P6 Management/compliance (8 weeks)

- Web UI modules; OIDC/RBAC; config diff/commit.
- SNMP MIBs and traps; streaming telemetry.
- Audit chain; retention; export; legal-hold UI.

Exit: G6 — command/API coverage, compliance query targets, security review.

## 9. P7 Hardening (10 weeks)

- 72-hour soak; chaos suite; failure matrix.
- Performance matrix; regression baselines.
- Penetration test; dependency and license review.

Q-30 firmware/driver/DPDK/VPP support and upgrade policy decision is due at G7.

Exit: G7 — all failure tests pass, no critical/high finding, performance targets met or waived.

## 10. P8 Release (4 weeks)

- Packaging, upgrade/rollback drill, docs refresh.
- Release candidate, sign-off, known-limitations list.

Exit: G8 — release checklist complete.

## 11. Staffing and parallelization

| Track | Phase peak |
|---|---|
| Dataplane/C | P1-P5 |
| Control plane/Rust | P0-P7 |
| Frontend | P6 |
| QA | P1-P8 |
| Security | P0, P6-P7 |
| SRE/packaging | P0, P8 |

## 12. Related documents

- `IMPLEMENTATION_BLUEPRINT.md`, `ACCEPTANCE_GATES.md`, `RISK_REGISTER.md`
- `../12-validation/`
