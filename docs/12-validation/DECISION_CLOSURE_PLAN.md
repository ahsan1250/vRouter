# Decision Closure Plan — Engineering Baseline for Owner Review

> Document ID: VROUTER-VAL-005 | Version: 0.1.0-draft | Status: Proposed engineering baseline; owner approvals pending where identified
> Phase: 4 | Last updated: 2026-12-04

## 1. Purpose and decision rule

This document turns the remaining open-question register into explicit recommended defaults, scope
boundaries, dependencies and closure evidence. It is not a blanket approval. Existing accepted ADRs
remain binding. Engineering proposals become binding only after the architecture owner records approval;
legal, regulatory, product and operational decisions remain with their named owners.

**Closure labels**

- **Resolved by accepted ADR:** already decided; update the register to stop presenting it as open.
- **Engineering baseline proposed:** technical default is defined; architecture owner ratification and/or tests remain.
- **Owner input required:** cannot be truthfully selected by engineering alone.
- **Deferred:** intentionally outside v1, with no v1 capability claim.

## 2. Recommended v1 product baseline

| Domain | Recommended v1 baseline | Boundary / closure evidence |
|---|---|---|
| Deployment | Single-node Linux x86-64 appliance | No multi-node HA claim; ADR-0021 |
| Control plane | Rust services with explicit single-writer/sharded ownership | Existing ADR-0002/0007 |
| Dataplane | VPP + DPDK, C plugins and narrow C ABI | Existing ADR-0001/0003 |
| Routing | Native IPv4/IPv6 dual-stack; BGP, OSPFv2/v3, IS-IS, BFD, VRF, ECMP | Existing routing ADRs; protocol conformance and scale tests |
| Subscriber access | PPPoE and IPoE; RADIUS AAA; DHCPv4/v6 and PD | RADIUS interoperability and IPv6 test matrix |
| NAT | NAT44/NAPT, CGNAT, PBA and DET44 | Existing ADR-0009/0010; legal log mode remains gated |
| QoS | UP subscriber ingress policing; DOWN subscriber egress shaping/HQoS | No ingress queueing/shaping in v1 unless separately approved |
| ASN classification | BGP RIB-derived origin-AS prefix map; usable as explicit QoS/ACL match input, not trust | Unknown/MOAS/anycast/stale mapping falls to configured unknown class |
| Security | Stateless ACL, CoPP, anti-spoof/uRPF and access protections | ADR-0023; stateful firewall/IPS/ALG out of v1 |
| Multi-tenancy | Single operator/admin domain; VRF is not a tenant security boundary | Separate ADR required for multi-tenant administration |
| ML/AI | Out of v1 | No runtime dependency |
| Compliance | Metadata-only technical capability; block/binding logging as default lab mode | No PTA compliance claim; Legal sets retention and mandatory event detail |
| Event pipeline | Per-worker bounded rings -> collector -> mandatory local WAL/spool -> pluggable sink | Broker optional; no synchronous DB/broker operation in packet path |
| Persistence | PostgreSQL for transactional state/config; ClickHouse for logs/analytics; VictoriaMetrics for metrics | Exact deployment split/BOM must fit measured memory and storage budgets |
| SNMP | Native agent and MIB architecture; enterprise OID remains placeholder | Production OID blocked until assigned/verified IANA PEN |
| Upgrade | A/B upgrade with rollback; dataplane ABI change treated as maintenance outage | 10-minute target provisional until drill evidence |
| Recovery | Process restart/reconcile; node loss drops sessions and requires re-authentication | No HA or hitless node recovery claim |

## 3. Question-by-question disposition

| ID | Recommended disposition | Closure condition |
|---|---|---|
| Q-01 | Owner input required: legal retention schedule per event class | Written Legal/Compliance schedule; no engineering guess |
| Q-02 | Engineering baseline: PBA/DET44 block/binding logs by default; bounded optional per-flow mode | Legal accepts evidence model; Performance proves event-rate and storage budget |
| Q-03 | Deferred: lawful access outside v1; preserve audited extension boundary | Separate legal workflow and ADR if mandated |
| Q-04 | Engineering baseline: on-prem capable, TLS in transit, encrypted backups/at-rest, managed keys and rotation; Legal confirms residency/custody/export rules | Legal/Security sign-off and key recovery drill |
| Q-05 | Resolved by accepted ADR-0021: single-node v1; no multi-node HA claim | Update register to reference ADR-0021; state recovery matrix is still required |
| Q-06 | Engineering baseline: report per-port, per-direction, bidirectional and aggregate separately; compact 40G+40G and reference 100G+100G are different profiles | Architecture/Performance ratification; benchmark records |
| Q-07 | Engineering baseline: 64-byte tests reported per port/per direction and aggregate separately; no guaranteed 100G-per-port 64B claim | Named NIC/BOM and zero-loss benchmark |
| Q-08 | Owner-confirmed vendor/speed envelope: standard Intel and NVIDIA/Mellanox PCIe DPDK NICs at 10/25/40/100/200/400G; exact SKUs remain unvalidated | Qualify exact NIC, firmware, kernel/RDMA driver, PMD, VPP, PCIe and NUMA combinations; no family-wide certification |
| Q-09 | Owner input: obtain/verify IANA Private Enterprise Number; never use 99999 in production | Assigned PEN and regenerated MIBs |
| Q-10 | Engineering baseline: mandatory local WAL/spool; broker optional behind Kafka-compatible interface; direct sink allowed only after replay/durability tests | Architecture approval; compare WAL-only and broker sink under failure/load |
| Q-11 | Resolved by accepted ADR-0022: native dual-stack IPv6 is core; transition features separate | Update register to reference ADR-0022 |
| Q-12 | Resolved by accepted ADR-0023: stateless ACL/CoPP v1; stateful firewall, ALG and IPS excluded | Update register; separate future ADR for expansion |
| Q-13 | Deferred: no ML/AI in v1; no forwarding/control-loop dependency | Revisit post-GA only |
| Q-14 | Engineering baseline: publish tested minimum/recommended/maximum profiles, not a universal minimum | Sizing study at 10K/50K/100K sessions and feature mixes |
| Q-15 | Engineering baseline: A/B upgrade, explicit outage/session-impact reporting; 10-minute rollback remains provisional | Named-hardware upgrade/rollback drill |
| Q-16 | Engineering baseline: encrypted change-triggered + daily full backups, manifest/hash verification, monthly restore drill; RPO/RTO remain owner/SRE inputs | SRE approves per-data-class RPO/RTO and restore evidence |
| Q-17 | Proposed product baseline: single-operator v1; no tenant-scoped admin/billing/quotas; VRF is not tenant isolation | Product owner confirmation |
| Q-18 | Engineering baseline: FreeRADIUS baseline plus two selected commercial RADIUS vendors; do not claim unnamed vendors | Product/QA names vendors and completes auth/accounting/CoA/DM/failover/IPv6 matrix |
| Q-19 | Engineering baseline: NAT64, DNS64 and 464XLAT separately scoped optional transition features; not prerequisites for native IPv6 | Feature requirements, logging and independent acceptance tests |
| Q-20 | Engineering baseline: IPv6 conformance matrix includes ND/RA/DAD, IPv6CP, DHCPv6 IA_NA/IA_PD, PD exhaustion/renumbering, dual-stack failure and per-family accounting | G3 test suite passes on supported hardware |
| Q-21 | Engineering baseline: adopt P-01..P-16; add compact C28 workload suite and full feature-combination runs | Performance owner ratifies model; repeatable raw benchmark evidence |
| Q-22 | Owner/platform input: compact platform is 2 sockets x 14 physical cores; exact CPU SKU, DIMMs, NICs, risers and PCIe map unknown | Platform BOM and per-port NUMA map |
| Q-23 | Engineering baseline: compare mandatory WAL-only path with optional broker; do not require Redpanda | 1K/10K/50K/100K events/s durability, backpressure and recovery comparison |
| Q-24 | Engineering baseline: single-writer ownership; PostgreSQL authoritative config/leases; subscriber checkpoint + RADIUS re-auth; NAT/PBA journal; route state recomputed from peers; logs replay from WAL | Approve state ownership matrix; define RPO/RTO by owner; failure drills |
| Q-25 | Owner input: NTP/PTP strategy, UTC storage, RFC3339 export, monotonic sequence and skew alarms are engineering baseline; legal accuracy threshold unknown | Legal/Compliance defines required accuracy |
| Q-26 | Engineering baseline: metadata-only; no payload capture by default | Legal confirms any additional mandatory fields |
| Q-27 | Owner input: dual-control legal hold, audited place/extend/release, deletion blocked while held | Legal sets authorized roles, duration and release authority |
| Q-28 | Deferred: breach notification procedure is operational/legal post-GA unless contract requires earlier | Legal incident-response plan |
| Q-29 | Engineering baseline: test Framed-IPv6-Prefix, Delegated-IPv6-Prefix, NAS-IPv6-Address, IPv6-only/dual-stack, PD, interim accounting, CoA/DM and failover | Execute with FreeRADIUS and two named commercial servers |
| Q-30 | Engineering baseline: pinned, signed support matrix and patch/rollback policy for kernel, NIC firmware, DPDK PMD and VPP | Exact supported combinations qualified before release |
| Q-31 | Partially resolved: 2 sockets x 14 physical cores confirmed; exact CPU SKU remains owner/platform input | Confirm CPU SKU, stepping, frequency, microcode, SMT and BIOS |
| Q-32 | Owner target confirmed: 100K sessions, 40G ingress + 40G egress, <=10% sustained / <=25% peak CPU are desired objectives, not proven guarantees | Product accepts target as aspirational; Performance defines feasibility gates and benchmark evidence |
| Q-33 | Engineering baseline: exactly one effective named Filter-Id when profile selection is mandatory; missing/unknown/duplicate/conflicting values reject or quarantine per explicit auth policy; no unlimited fallback. If optional, only an explicitly configured finite default profile may apply | Product chooses reject vs quarantine and whether Filter-Id is mandatory for all subscriber classes |
| Q-34 | Engineering baseline: origin-AS classification is in v1 as optional policy metadata/match input; never a trust signal or implicit override. Unknown/MOAS/ambiguous/stale prefixes map to unknown class | Routing owner approves edge-case semantics; BGP churn/VRF test suite |
| Q-35 | Resolved by accepted ADR-0023: stateless ACL only in v1; ADR-0024 remains unapproved proposal | Update register; no stateful firewall implementation in v1 |
| Q-36 | Deferred with stateful firewall: no v1 conntrack capacity or new-flow-rate claim | If stateful firewall is later approved, define flows, CPS, timeout, memory and benchmark profile in a new ADR |
| Q-37 | Engineering baseline: UP ingress policing/remarking; DOWN egress shaping/HQoS. Ingress shaping/queueing excluded from v1 unless separately approved | QoS owner ratifies; UP/DOWN directional tests |
| Q-38 | Owner/platform input: NIC/PCIe-to-socket topology cannot be inferred from core count | Exact server/NIC SKU, slot/riser, PCIe link width and NUMA map |
| Q-39 | Engineering baseline: POLICY_PRECEDENCE.md is the candidate order; explicit security deny and mandatory safety checks cannot be overridden; subscriber profile wins over ASN fallback; unknown ASN maps to unknown/default class | Product/Architecture/Security/QoS ratify precedence and policy truth tables |
| Q-40 | Project-owner approved v1 named RADIUS group model: one auth + one accounting endpoint, IP literals only, attachment-scoped 802.1Q/QinQ, session pinning, global Filter-ID, auth-endpoint-only CoA trust | OpenAPI 3.1 validation, all-14-file protoc compile, Buf lint and Buf/oasdiff breaking checks passed in CI run 47243792336 on 2026-12-04; runtime acceptance remains G3 |

## 4. Explicit compact-profile constraints

- Confirmed CPU topology: 28 physical cores, 2 sockets x 14 cores.
- Desired load: 100K sessions; 40 Gbps ingress + 40 Gbps egress = 80 Gbps aggregate.
- CPU objectives: <=10% sustained = 2.8 physical-core equivalents; <=25% peak = 7.0.
- The 56-core reference profile and its 100G + 100G target remain separate.
- The exact CPU SKU, memory capacity/population, SMT state, BIOS NUMA mode and NIC/PCIe placement
  remain unspecified. Do not fill these with assumptions.
- Minimum-frame tests are a feasibility gate. No line-rate claim follows from an IMIX result.
- Stateful firewall is excluded from the v1 combined workload unless ADR-0024 is explicitly approved.

## 5. G0 readiness recommendation

G0 can close only after the architecture owner ratifies the engineering baselines for Q-06, Q-07,
Q-10, Q-14, Q-15, Q-16, Q-18, Q-20, Q-21, Q-23, Q-24, Q-29, Q-30, Q-33, Q-34, Q-37 and Q-39;
Platform supplies the exact compact BOM for Q-31/Q-38; and Product confirms Q-17/Q-32/Q-33/Q-35.
Legal-only Q-01/Q-04/Q-09/Q-25/Q-27 block compliance claims and release gates that depend on those
obligations, but do not justify inventing legal values in engineering documents.

**Scoped owner authorization recorded 2026-12-04:** the project owner approved G0 source implementation
for the hardware discovery subsystem only (Rust vrouter-hwprobe and C DPDK/VPP hwcap integration),
tracked in [draft PR #3](https://github.com/ahsan1250/vRouter/pull/3). This scoped approval does not
close the overall G0 gate, approve unrelated product source subsystems, certify any NIC SKU, or waive
Q-08 exact SKU/tuple qualification, Q-22/Q-31/Q-38 hardware BOM/topology decisions, Q-30 VPP/DPDK/
firmware policy, or the other baselines listed above. No performance result is claimed.
