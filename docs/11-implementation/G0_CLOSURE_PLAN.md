# G0 Closure Plan — Blocking Decision Packages

> Document ID: VROUTER-IM-007 | Version: 0.1.0-draft | Status: Proposed plan for owner review; no decision is approved
> Phase: 4 | Last updated: 2026-12-05

**This document approves nothing.** It defines what each G0-blocking decision must contain, who must
sign it, the minimum evidence required, and a recommended default written as a draft ADR with status
`PROPOSED`. A question moves to `APPROVED` only when its named owner records an explicit approval in
[OPEN_QUESTIONS.md](../12-validation/OPEN_QUESTIONS.md) or a superseding accepted ADR. A recommendation
in this plan is not an approval, a waiver, or a support commitment.

## 1. Purpose and scope

[ACCEPTANCE_GATES.md](ACCEPTANCE_GATES.md) G0 requires a signed decision register entry for Q-05, Q-08,
Q-10, Q-14, Q-22, Q-23 and Q-24. This plan turns those seven entries into reviewable decision packages.
It does not re-open decisions already made by accepted ADRs, and it does not replace the consolidated
dispositions in [DECISION_CLOSURE_PLAN.md](../12-validation/DECISION_CLOSURE_PLAN.md) or the technical
rationale in [TECHNICAL_RECOMMENDATIONS.md](../12-validation/TECHNICAL_RECOMMENDATIONS.md).

**Draft ADR identifiers.** `D-Q05` ... `D-Q24` are working labels inside this plan. They are not
allocated ADR numbers, are not files in `docs/10-decisions/`, and must not be cited as accepted ADRs.
If an owner later wants a binding ADR, the architecture owner allocates the next free number and moves
the text through the normal ADR process.

**Closure rule.** A package closes only when all four conditions hold:

1. The named owner signs the decision record with an explicit decision, not a preference.
2. The minimum evidence in this plan is attached to the milestone record.
3. The register row is updated by the owner, with the date and the evidence link.
4. Any accepted ADR that the decision changes is revised or superseded explicitly.

Engineering analysis, a merged document, or this plan alone never closes a package.

| Status used here | Meaning |
|---|---|
| `PROPOSED` | A recommendation exists in this plan; no owner signature |
| `OPEN` | No recommendation accepted; a default may exist for lab use only |
| `APPROVED` | Owner signature recorded in the register or an accepted ADR |
| `DEFERRED` | Deliberately outside v1; no v1 claim |

## 2. G0 decision map

| ID | Decision | Class | Owner | Register status | G0 closure artifact |
|---|---|---|---|---|---|
| Q-05 | Multi-node HA posture and state boundaries | HYBRID | Product/Architecture | Resolved by ADR-0021; recovery matrix outstanding | Signed scope confirmation + approved state matrix |
| Q-08 | Exact NIC SKUs and software/host tuples | ENGINEERING | Platform | Vendor/speed envelope confirmed; SKU qualification open | Signed candidate manifest + reference tuple + NIC-Q records + fail-closed tests |
| Q-10 | Durable log buffer technology | ENGINEERING | Architecture | PROPOSED | Decision record + measured option comparison + ADR-0014/0015 revision draft |
| Q-14 | Minimum hardware sizing | ENGINEERING | Platform/Performance | PROPOSED | Approved study plan + explicit no-minimum statement |
| Q-22 | Exact BOM, PCIe, NUMA and memory population | ENGINEERING | Platform | PROPOSED | Signed BOM table (or explicit no-BOM-claim) + validation plan |
| Q-23 | Event pipeline option comparison | ENGINEERING | Architecture | PROPOSED | Measured comparison + sink selection + capacity model |
| Q-24 | HA state ownership, recovery and future sync | HYBRID | Architecture/Product | PROPOSED | Approved state matrix + failure-domain table + interface rules |

```mermaid
flowchart LR
  Q05[Q-05 HA posture] --> Q24[Q-24 state model]
  Q08[Q-08 NIC SKU/tuple] --> Q14[Q-14 sizing]
  Q08 --> Q22[Q-22 BOM/PCIe/NUMA]
  Q14 <--> Q22
  Q10[Q-10 durable buffer] <--> Q23[Q-23 event pipeline]
```

Dependencies are not a license to approve one package on the promise of another. A package may be
signed with an explicit dependency condition, but the condition must name the blocking artifact and
the owner who must supply it.

## 3. Q-05 — Multi-node HA requirement and v1 posture

| Field | Entry |
|---|---|
| Decision needed | Confirm single-node v1 with no HA claim, and approve the state ownership, persistence, recovery and future-sync boundaries that keep later HA from requiring invasive redesign. |
| Owner / approvers | Product/Architecture. Architecture owner ratifies the state model; Product confirms the scope and SLA wording. |
| Current status | `RESOLVED BY ADR-0021` for single-node scope. The state ownership/persistence matrix is **not approved**. |
| Gate | BLOCKING — G0 for the v1 state model; POST-GA for the HA feature. |
| Dependencies | Q-24 (state model), Q-15 (upgrade), Q-16 (backup). |

### Minimum evidence

- A signed scope statement that v1 is single-node, with no multi-node HA, no hitless failover and no
  node-loss SLA claim, referencing [ADR-0021](../10-decisions/ADR-0021.md).
- The state ownership/persistence matrix from
  [TECHNICAL_RECOMMENDATIONS.md](../12-validation/TECHNICAL_RECOMMENDATIONS.md) section 6.1, reviewed
  row by row: owner, persistence, v1 recovery, future sync interface and RPO/RTO disposition.
- The failure-domain table from section 6.2, accepted as the v1 recovery statement.
- The future interface list from section 6.3 accepted as a design constraint, not as implemented
  behavior.
- A cross-document check that no requirement, README, NFR, test plan or release note claims HA,
  failover, hitless upgrade or an HA SLA.
- A reference to the Q-24 package and its signed artifact.

### Recommended default — Draft ADR D-Q05 (PROPOSED)

**Status:** `PROPOSED` — not approved. ADR-0021 remains the accepted scope decision.

**Context.** Single-node v1 is already accepted. The remaining risk is that state ownership and
recovery boundaries are left implicit, so a later HA feature requires redesign of every service.

**Recommended decision.**

1. v1 is a single-node appliance. Do not claim multi-node HA, session preservation on node loss,
   hitless failover or an HA RTO.
2. Adopt the section 6.1 state ownership and persistence matrix as a binding design constraint for v1.
3. Adopt the section 6.2 failure-domain table as the v1 recovery statement.
4. Require the section 6.3 interfaces to be versioned before any HA implementation, and keep all
   state synchronization out of the packet path.
5. Any HA implementation requires a new accepted ADR that extends or supersedes ADR-0021.
6. RPO/RTO values remain owner inputs; v1 recovery is restart/reconcile with subscriber
   re-authentication, not failover.

**Consequences.** The scope is honest and testable. Node loss drops sessions and requires
re-authentication. The cost is explicit state ownership work now; the benefit is that future HA does
not require rewriting service boundaries.

**Rejected alternatives.** Multi-node HA in v1: rejected because no state model, fencing, sync
interface or failure evidence exists. Deferring all state work: rejected because it makes later HA
invasive and leaves v1 recovery undefined.

**What would reverse this default.** Product requires HA in v1, or a customer contract makes node-loss
session preservation mandatory. In that case stop G0, write the HA ADR, define fencing and sync, and
fund the failure tests before any HA claim.

## 4. Q-08 — Exact NIC SKUs and software/host tuples

| Field | Entry |
|---|---|
| Decision needed | Which exact adapter SKUs and which firmware/driver/DPDK/VPP/PCIe/NUMA tuples are the G0 reference set, and which candidates remain explicitly unqualified. |
| Owner / approvers | Platform. Architecture owner ratifies the engineering decision. |
| Current status | Vendor and speed envelope confirmed by the project owner: Intel and NVIDIA/Mellanox PCIe adapters at 10/25/40/100/200/400G. Exact SKU and tuple qualification remains **OPEN**. |
| Gate | BLOCKING — G0. |
| Dependencies | Q-14 (sizing), Q-22 (BOM), Q-30 (firmware/upgrade policy), Q-38 (compact topology). |

### Minimum evidence

- A signed candidate manifest with exact ordering codes and status for all rows in
  [NIC_QUALIFICATION_MATRIX.md](../01-architecture/NIC_QUALIFICATION_MATRIX.md): Intel X520-DA2,
  X710-DA2, XXV710-DA2, XL710-QDA2, E810-CQDA2, E830-CQDA2; NVIDIA ConnectX-8 C8180
  (900-9X81E-00EX-ST0) and C8240 (900-9X81Q-00CN-ST0).
- For each G0 reference adapter: PCI vendor/device/subsystem IDs, BDF, physical port map and
  transceiver/optic identity.
- The software tuple: adapter firmware/NVM, ICE DDP package type/version/SHA-256 where applicable,
  kernel and RDMA driver, DPDK release/commit/build flags, VPP release/commit/integration mode and
  binding mode.
- The host tuple: server/BIOS, PCIe slot and riser, negotiated generation/width under load, NUMA node
  per port, hugepage allocation and IRQ/worker affinity.
- NIC-Q-001..014 records opened for every manifest row, with owner, status and artifact link.
  Recommended G0 bar: NIC-Q-001..010 evidence populated for the two reference adapters; Q-011..014
  planned and owned, not claimed as passed.
- Fail-closed negative-test logs: an unknown, candidate-only or unqualified adapter must be rejected
  by preflight or refused for dataplane binding, never silently bound.
- No family-wide certification and no throughput guarantee in any artifact.

### Recommended default — Draft ADR D-Q08 (PROPOSED)

**Status:** `PROPOSED` — not approved.

**Context.** The owner selected the vendor and speed envelope. Model variants differ in PCIe width,
firmware, queue limits, media and NUMA behavior, so a family name is not a qualification.

**Recommended decision.**

1. Use **Intel E810-CQDA2** (`ice`) and **NVIDIA ConnectX-8 C8240** (`mlx5`) as the two G0 reference
   adapters for the dual-port 100G profile. Keep C8180 as the candidate for single-port 400G profiles.
2. Pin one exact tuple per reference adapter: OS/kernel, kernel/RDMA driver, firmware/NVM, DDP where
   applicable, DPDK release/commit, VPP release/commit and binding mode. The DPDK 26.11 reference
   values in the NIC matrix (for example ICE 2.7.6, DDP 1.3.59/1.3.63, E810 FW 5.10, i40e 2.30.83,
   X710-family FW 9.58) are guide values, not mandates; record the exact tested values.
3. Do not use X520-DA2 for new builds by default. Keep it as a legacy candidate with a lifecycle
   review.
4. Keep X710/XXV710/XL710/E830 and C8180 as candidates. No row becomes production-supported until its
   full NIC-Q record passes.
5. G0 acceptance means the matrix is started and the reference tuples are evidenced, not that every
   SKU is qualified. Production support is a later gate.
6. Publish no line-rate, per-port or aggregate throughput claim from NIC-Q-013 until a benchmark
   record exists.

**Consequences.** G0 gets a concrete, testable reference pair without falsely certifying a family.
The cost is that other SKUs remain unavailable for support claims until tested.

**Rejected alternatives.** Certify by family: rejected because PCIe, firmware and queue behavior
differ by SKU. Qualify every SKU before G0: rejected because it delays foundations without reducing
the fail-closed risk, provided preflight rejects unqualified hardware.

**What would reverse this default.** Lab availability, optics/media limits or a customer requirement
that names a different exact SKU. The replacement must still carry the full tuple and NIC-Q evidence.

## 5. Q-10 — Durable log buffer technology

| Field | Entry |
|---|---|
| Decision needed | Select the durable log buffer architecture: bounded local WAL/spool, optional Kafka-compatible broker, Redpanda, or direct durable sink, with an explicit durability and backpressure contract. |
| Owner / approvers | Architecture. Security and Compliance review the loss and retention implications. |
| Current status | `PROPOSED` — broker abstraction selected by ADR-0014/ADR-0015; product and sink not selected. |
| Gate | BLOCKING — G0. |
| Dependencies | Q-02 (per-flow volume), Q-23 (pipeline comparison). |

### Minimum evidence

- A decision record comparing WAL-only, WAL + broker and WAL + direct sink at 1K, 10K, 50K and
  100K events/s.
- Measurements: enqueue p50/p99, collector CPU, RSS, disk write rate, fsync cost, end-to-end lag,
  loss and duplicate rate.
- Failure injection: collector kill, broker kill, ClickHouse/sink kill, disk full and network
  partition. Record recovery time and the loss bound for each case.
- The backpressure policy: bounded queue, drop-oldest or block, loss counter and alarm.
- Proof that no synchronous broker or database write exists in the packet-forwarding path.
- A license and distribution review for any broker candidate, including Redpanda.
- Draft revisions to [ADR-0014](../10-decisions/ADR-0014.md) and
  [ADR-0015](../10-decisions/ADR-0015.md) that make the local WAL mandatory and the broker optional.

### Recommended default — Draft ADR D-Q10 (PROPOSED)

**Status:** `PROPOSED` — not approved.

**Context.** The collector can lose buffered events on crash if it relies on memory alone. A broker
adds durability and replay but also CPU, memory, operations and license risk.

**Recommended decision.**

1. Make a bounded local WAL/spool mandatory in the collector. Write a durable record before
   acknowledging upstream, with an explicit fsync policy and a loss counter.
2. Keep the broker optional behind a Kafka-compatible abstraction. Do not make Redpanda or any
   specific broker mandatory.
3. Allow a direct ClickHouse sink only after replay, duplicate and recovery tests pass.
4. Prohibit synchronous database or broker writes in the packet path.
5. Select the sink at G0 from the measured comparison. If the comparison is incomplete, the default
   is **WAL + direct ClickHouse** with the broker deferred; a broker cannot become mandatory without
   the comparison.
6. Revise ADR-0014 and ADR-0015 to state the WAL requirement and the broker-optional status.

**Consequences.** Durability does not depend on a broker. Operators who want replay can add one. The
cost is disk I/O and spool capacity planning.

**Rejected alternatives.** Native queues alone: rejected because they lose data on process crash.
Mandatory Redpanda: rejected because it adds license and operational lock-in without measured benefit.
Synchronous DB writes: rejected because they would put storage latency in the forwarding path.

**What would reverse this default.** A measured broker result that materially improves recovery or
loss bounds at acceptable CPU/RAM, or a compliance requirement for replicated transport. Either must
come with the failure and license evidence.

## 6. Q-14 — Minimum hardware sizing

| Field | Entry |
|---|---|
| Decision needed | Define the supported minimum, recommended and maximum configurations for 10K, 50K and 100K subscribers per feature mix, or explicitly refuse to assert a minimum until the study is complete. |
| Owner / approvers | Platform/Performance. Architecture owner ratifies the engineering baseline. |
| Current status | `PROPOSED` — no minimum is asserted. |
| Gate | BLOCKING — G0 for the study plan and the no-minimum statement. |
| Dependencies | Q-08 (NIC), Q-22 (BOM), Q-30 (firmware), Q-32 (compact objectives). |

### Minimum evidence

- An approved sizing study plan with the variables from
  [TECHNICAL_RECOMMENDATIONS.md](../12-validation/TECHNICAL_RECOMMENDATIONS.md) section 4.5: CPU cores
  per socket 8/16/24/28, memory 64/128/192 GB and 4 vs 6 channels, NIC configurations, PCIe Gen3/Gen4
  x16 and x8, subscriber counts 10K/50K/100K, feature mixes, and the combined workload.
- Named lab hardware, measurement method, pass criteria, artifact template and owners per row.
- A statement that no universal 16-core / 64 GB / 2 x 100G minimum is accepted.
- An explicit no-minimum-claim statement in the hardware and performance documents until results
  exist.
- Later closure evidence: the study report with minimum/recommended/maximum per profile and the
  limiting resource stated per row.

### Recommended default — Draft ADR D-Q14 (PROPOSED)

**Status:** `PROPOSED` — not approved.

**Context.** Subscriber scale, NAT, QoS, logging and database placement change CPU, memory and NIC
needs. A single minimum either overprices small deployments or under-sizes large ones.

**Recommended decision.**

1. Do not publish a universal minimum. Publish tested profiles only.
2. At G0, approve the study plan and the interim statement "no minimum hardware configuration is
   asserted". This is the Q-14 G0 decision.
3. Run the study across the section 4.5 variables and feature mixes.
4. Publish minimum, recommended and maximum per profile, with the limiting resource named in each
   row.
5. Keep the compact 2 x 14-core, 100K-session, 40G + 40G profile separate from the 56-core,
   100G + 100G reference profile.
6. Treat Q-32's CPU objectives as aspirational until measured; do not convert them into a sizing
   guarantee.

**Consequences.** G0 can close without inventing hardware numbers. Sales and support must wait for
profiles before quoting a minimum. The cost is lab time; the benefit is a defensible support matrix.

**Rejected alternatives.** Assert 16 cores / 64 GB / 2 x 100G as the minimum: rejected because it is
unmeasured and likely wrong for both small and large profiles. Delay G0 until the full study is
complete: rejected because the gate requires an approved plan, not finished results.

**What would reverse this default.** A contract that requires a minimum before the study. The
replacement must name the exact profile, the evidence source and the limits, or be recorded as a
time-bound waiver.

## 7. Q-22 — Exact BOM, PCIe, NUMA and memory population

| Field | Entry |
|---|---|
| Decision needed | Define the exact server BOM, CPU, DIMM population, NIC count/ports, PCIe slot/riser map and NUMA layout for each supported configuration, and state what "2 x 100G" means per profile. |
| Owner / approvers | Platform. Performance reviews the PCIe/NUMA arithmetic; Architecture ratifies the engineering decision. |
| Current status | `PROPOSED` — exact BOM not defined. Only the 2 sockets x 14 physical cores topology is owner-confirmed. |
| Gate | BLOCKING — G0. |
| Dependencies | Q-08 (NIC), Q-14 (sizing), Q-30 (firmware), Q-31/Q-38 (CPU SKU and compact topology). |

### Minimum evidence

- A signed BOM table per supported profile: server model, BIOS version and NUMA mode, CPU SKU,
  stepping, base frequency, microcode, SMT state, DIMM count/capacity/speed/rank and population per
  channel, NIC count/ports/slots/risers, PSU and cooling.
- The PCIe arithmetic per profile, including the negotiated generation and width under load.
- NIC-Q-002 (PCIe) and NIC-Q-010 (NUMA) evidence for the reference adapter placement.
- A per-profile statement of what "2 x 100G" means: two single-port NICs, one dual-port NIC, or
  100G ingress + 100G egress.
- Correction records for the prior CPU name/frequency error and the invalid memory population.
- An explicit statement that no BOM is supported until the table is signed and validated.

### Recommended default — Draft ADR D-Q22 (PROPOSED)

**Status:** `PROPOSED` — not approved. No exact CPU SKU or DIMM part number is asserted here.

**Context.** PCIe and NUMA placement determine achievable throughput. A dual-port NIC in one slot and
two single-port NICs across two sockets have different bandwidth and locality. A single PCIe Gen3 x16
slot carries about 15.75 GB/s per direction: one 100G full-duplex port fits, two 100G ports at full
duplex do not.

**Recommended decision.**

1. Do not approve a BOM by inference. G0 requires a Platform-signed BOM table, even if the table is
   marked "lab validation pending". A guessed BOM does not close Q-22.
2. Use the owner-confirmed 2 sockets x 14 physical cores as the compact topology. Leave the exact CPU
   SKU, stepping, frequency and microcode as Platform inputs.
3. Require a valid 6-channel-per-socket memory population. Do not repeat the invalid "128 GB at 6
   channels" statement; the exact DIMM count and capacity are Platform inputs.
4. Define "2 x 100G" per profile. For the reference 100G ingress + 100G egress profile, the candidate
   is one dual-port 100G NIC in a CPU-local Gen3 x16 slot. Two ports at full bidirectional 100G each
   is a separate profile that requires two slots and two CPU-local placements.
5. Validate negotiated PCIe width/speed under load and per-port NUMA locality before publishing the
   profile.
6. Keep the 56-core reference profile and the compact 2 x 14-core profile separate; do not transfer a
   BOM or a performance result between them.

**Consequences.** G0 can record an exact, testable configuration without inventing one. The cost is
Platform lab time; the benefit is that performance targets are tied to a real host.

**Rejected alternatives.** Publish the old "Xeon Gold 8280, 128 GB, 2 x 100G" text: rejected because
the CPU name, frequency, memory population and NIC meaning are wrong or ambiguous. Publish a
family-level BOM: rejected because slot, riser and DIMM population change the result.

**What would reverse this default.** A Platform decision to support a different server model or a
different NIC placement. The replacement still needs the full table, PCIe arithmetic and NIC-Q-002/
NIC-Q-010 evidence.

## 8. Q-23 — Event pipeline option comparison and selection

| Field | Entry |
|---|---|
| Decision needed | Select the event pipeline on measured throughput, durability, backpressure, recovery, CPU/RAM and operational complexity, and record the sink decision. |
| Owner / approvers | Architecture. Performance runs the comparison; Security reviews exposure; Compliance reviews loss and retention. |
| Current status | `PROPOSED` — comparison required. |
| Gate | BLOCKING — G0. |
| Dependencies | Q-02 (per-flow volume), Q-10 (durable buffer). |

### Minimum evidence

- The comparison at 1K, 10K, 50K and 100K events/s for: native bounded queues, local WAL/spool,
  async persistence, Kafka-compatible broker, Redpanda and direct database sink.
- Per option: throughput, p50/p99 enqueue latency, CPU, RSS, disk write/fsync, end-to-end lag, loss,
  duplicate rate, recovery time, operational steps and license terms.
- Failure results for collector, broker, sink and disk-full cases, including the loss bound.
- A capacity model tied to the Q-02 event volume and the retention requirement.
- A single decision record that names the selected sink and the rejected options. It must not
  contradict the Q-10 record.

### Recommended default — Draft ADR D-Q23 (PROPOSED)

**Status:** `PROPOSED` — not approved.

**Context.** The broker abstraction exists, but no measured comparison supports a product choice.
Native queues alone are insufficient for durability; a broker adds operations and license risk.

**Recommended decision.**

1. Compare the mandatory WAL-only path with an optional Kafka-compatible broker. Do not require
   Redpanda.
2. Keep the broker optional and the WAL mandatory, consistent with D-Q10.
3. Select the sink at G0 from measured evidence. If the comparison is incomplete, default to
   WAL + direct ClickHouse and defer the broker.
4. Prohibit synchronous database or broker writes in the packet path.
5. Record the decision as one record shared with Q-10 so the two packages cannot select contradictory
   architectures.

**Consequences.** The pipeline has a durable floor and an optional scale-out path. The cost is the
comparison lab time and spool capacity; the benefit is a defensible capacity and operations plan.

**Rejected alternatives.** Broker-first: rejected until the comparison proves a benefit that justifies
the operational cost. Native-queues-only: rejected because it loses data on crash. Direct synchronous
database: rejected because it couples forwarding to storage latency.

**What would reverse this default.** A measured broker result that materially improves recovery or
loss at acceptable cost, or an operational standard that mandates a broker. Either must bring the
failure, capacity and license evidence.

## 9. Q-24 — HA state ownership, recovery and future sync interfaces

| Field | Entry |
|---|---|
| Decision needed | Approve who owns each state class, how it is persisted and recovered, the failure domains, and the versioned interfaces a future HA feature will use. |
| Owner / approvers | Architecture/Product. Architecture owns the state matrix; Product confirms the recovery and SLA wording. |
| Current status | `PROPOSED` — matrix proposed; no HA implementation. |
| Gate | BLOCKING — G0 for the state model; POST-GA for the HA feature. |
| Dependencies | Q-05 (HA posture), Q-15 (upgrade), Q-16 (backup). |

### Minimum evidence

- The state ownership matrix from
  [TECHNICAL_RECOMMENDATIONS.md](../12-validation/TECHNICAL_RECOMMENDATIONS.md) section 6.1, approved
  row by row: owner, persistence, v1 recovery, future sync interface and RPO/RTO disposition.
- The failure-domain table from section 6.2, accepted as the v1 recovery statement.
- Versioning rules for the future interfaces: checkpoint/delta stream, config replication, lease and
  NAT allocation journal, fencing/lease API, health/role/VIP movement, and HA-pair upgrade.
- A failure-drill plan for control-plane restart, dataplane restart, PostgreSQL failure, disk full,
  broker/sink failure and node loss, with the expected v1 behavior.
- Proof that no state synchronization sits in the packet path.
- A cross-check that no document claims HA, failover or session preservation on node loss.
- A statement that a new ADR is required before any HA implementation.

### Recommended default — Draft ADR D-Q24 (PROPOSED)

**Status:** `PROPOSED` — not approved.

**Context.** Single-node v1 is acceptable only if state ownership and recovery are explicit. Without
this, a future HA feature requires invasive changes and v1 recovery remains undefined.

**Recommended decision.**

1. Keep one authoritative writer per state class: config in `vrouter-config`, sessions in
   `vrouter-subscriber`, leases in `vrouter-ipoe`/DHCP, NAT/PBA blocks in `vrouter-policy`, routing in
   `vrouter-routing`, logs in `vrouter-log`, audit in `vrouter-api`/database, telemetry local.
2. Persist config and leases in PostgreSQL; checkpoint subscriber sessions every 30 s and re-authenticate
   on recovery; keep a NAT/PBA allocation journal; recompute routing from peers and BGP GR; replay logs
   from the WAL; verify the audit hash chain.
3. Define the versioned future interfaces listed in section 6.3 before any HA implementation. Keep all
   synchronization out of the packet path.
4. State that v1 node loss drops sessions and requires re-authentication. Do not claim an HA RTO.
5. Leave RPO/RTO per state class to the named owner; do not invent values. Record "not claimed in v1"
   where no HA exists.
6. Require a new accepted ADR before any HA implementation.

**Consequences.** Recovery behavior becomes testable and later HA has stable boundaries. The cost is
checkpoint I/O and interface work now; the benefit is avoided redesign and a defensible v1 statement.

**Rejected alternatives.** Leave state ownership implicit: rejected because recovery and future HA
become undefined. Implement HA now: rejected because fencing, sync, RPO/RTO and failure evidence do not
exist.

**What would reverse this default.** Product requires HA in v1 or a contract mandates node-loss
session preservation. Then stop G0, write the HA ADR, define fencing and sync, and fund the failure
tests before any HA claim.

## 10. Cross-cutting evidence rules

1. **Attach, do not narrate.** Every closure claim links to an artifact: log, dump, report, signed
   table or decision record. A sentence in a design document is not evidence.
2. **Name the tuple.** Hardware evidence states the exact server, BIOS, CPU, DIMM, NIC, firmware,
   driver, DPDK, VPP and PCIe/NUMA tuple. Software evidence states the exact commit and build flags.
3. **Separate lab from product.** A lab result is not a support claim. A reference tuple is not a
   family certification.
4. **No inferred approvals.** An owner signature is required. A merged pull request, a review comment
   or an engineering recommendation is not a signature.
5. **Fail closed.** Unqualified or unknown hardware must be rejected, not silently bound. The negative
   test is part of the evidence.
6. **One decision, one record.** Q-10 and Q-23 must share one sink decision. Q-05 and Q-24 must share
   one state matrix. Contradictory records do not close either package.
7. **No retroactive claims.** Do not backfill a decision date, evidence link or approval that did not
   exist at the time.

## 11. G0 exit checklist

G0 may be recorded as passed only when all of the following are true:

- [ ] Q-05: single-node scope confirmed and the state ownership/persistence matrix approved.
- [ ] Q-08: candidate manifest signed, reference tuples evidenced, NIC-Q records opened, fail-closed
      tests attached.
- [ ] Q-10: durable buffer decision record signed with the measured comparison and ADR revision draft.
- [ ] Q-14: sizing study plan approved and the no-minimum statement published.
- [ ] Q-22: exact BOM table signed for each supported profile, or an explicit no-BOM-claim decision
      recorded; "2 x 100G" defined per profile.
- [ ] Q-23: event pipeline comparison signed and the sink selected, consistent with Q-10.
- [ ] Q-24: state matrix, failure domains and versioned interface rules approved.
- [ ] Q-30 decision remains `OPEN`; disposition reconciled between the register and the G0 gate. If it
      remains G0-blocking, its approval is also required (see section 12).
- [ ] Every register row updated by its owner with date and evidence link.
- [ ] No decision marked `APPROVED` without a named owner signature.
- [ ] No performance, compliance, HA or support claim added by this plan.

If any item is missing, G0 remains open. A time-bound waiver may be recorded by the architecture owner,
but it must name the missing artifact, the risk, the owner and the expiry; a waiver is not an approval.

## 12. Open issues and register/gate mismatches

These are observations for the owners. This plan does not change any status.

1. **Q-30 is marked BLOCKING — G0/G7 in the register but is absent from the G0 row in
   [ACCEPTANCE_GATES.md](ACCEPTANCE_GATES.md).** Reconcile the two documents: either add Q-30 to the G0
   gate or reclassify it. Its decision status in this plan remains `OPEN`; the register row is
   `PROPOSED`, and no owner approval exists. Do not mark Q-30 approved, deferred or closed as part of
   G0.
2. **Q-05 is already resolved by ADR-0021 but still appears in the G0 blocking row.** Its G0 closure is
   the state-matrix approval, not a re-decision of single-node scope. Do not present it as an open
   HA debate.
3. **Q-08's gate wording is "validation matrix started", not "all SKUs qualified".** The plan keeps
   that distinction. Do not let a started matrix become a support claim.
4. **Q-14's gate requires an approved study plan, not finished results.** If an owner requires results
   before G0, G0 slips; record that explicitly rather than inventing a minimum.
5. **Q-22 cannot be closed by inference.** A BOM that is not signed and validated must be labelled
   candidate. The old CPU name, memory population and "2 x 100G" ambiguity must not reappear.
6. **Q-10 and Q-23 overlap.** Two separate records can select contradictory sinks. Use one shared
   decision record or make one explicitly subordinate to the other.
7. **Q-31, Q-32 and Q-38 are adjacent inputs, not part of this package.** The 2 x 14-core topology is
   confirmed; the exact CPU SKU, compact NIC topology and performance objectives still need their
   owners. They must not be inferred from this plan.

## 13. What this plan does not do

- It does not approve, defer or waive any question.
- It does not create ADR files or allocate ADR numbers.
- It does not authorize source code, a build or a test execution.
- It does not assert an exact R640 BOM, CPU SKU, DIMM population or PCIe/NUMA map.
- It does not claim performance, line rate, HA, compliance or production support.
- It does not replace [OPEN_QUESTIONS.md](../12-validation/OPEN_QUESTIONS.md),
  [DECISION_CLOSURE_PLAN.md](../12-validation/DECISION_CLOSURE_PLAN.md) or
  [TECHNICAL_RECOMMENDATIONS.md](../12-validation/TECHNICAL_RECOMMENDATIONS.md).

## 14. Related documents

- [Acceptance Gates](ACCEPTANCE_GATES.md)
- [Open Questions and Decisions Required](../12-validation/OPEN_QUESTIONS.md)
- [Decision Closure Plan](../12-validation/DECISION_CLOSURE_PLAN.md)
- [Technical Recommendations](../12-validation/TECHNICAL_RECOMMENDATIONS.md)
- [NIC Qualification Matrix](../01-architecture/NIC_QUALIFICATION_MATRIX.md)
- [Hardware Probe Implementation Specification](../01-architecture/HWPROBE_IMPLEMENTATION_SPEC.md)
- [Process Architecture](../01-architecture/PROCESS_ARCHITECTURE.md)
- [ADR-0007](../10-decisions/ADR-0007.md), [ADR-0014](../10-decisions/ADR-0014.md),
  [ADR-0015](../10-decisions/ADR-0015.md), [ADR-0021](../10-decisions/ADR-0021.md)
- [CGNAT Logging](../07-compliance/CGNAT_LOGGING.md)
