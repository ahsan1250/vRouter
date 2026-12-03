# ADR and Open-Question Consistency Report

> Document ID: VROUTER-VAL-006 | Version: 0.1.0-audit | Status: Draft for owner review
> Phase: 4 | Last updated: 2026-12-03

**No accepted ADR is modified by this report.** The report identifies where an accepted ADR and an open
question disagree, where a question is already answered by an ADR, where an ADR needs clarification, and
where owner ratification is missing. Proposed changes are listed with impact; they are not applied.

## 1. Method

- Read all 23 ADRs in `docs/10-decisions/`.
- Read all 30 questions in `OPEN_QUESTIONS.md`.
- Compare the ADR decision text with the question status, gate, owner, dependencies, and technical
  finding.
- Treat an ADR as binding only for the scope it states. An ADR that selects an architecture does not
  approve a product, a vendor, a hardware SKU, a legal position, or a performance result.

## 2. ADR-to-question map

| ADR | Status | Related questions | Consistency | Required action |
|---|---|---|---|---|
| ADR-0001 Dataplane framework | Accepted | Q-05, Q-08, Q-14, Q-21, Q-22, Q-30 | Architecture consistent; performance and hardware inputs unresolved | No ADR change; Q-08/Q-14/Q-21/Q-22/Q-30 remain blocking |
| ADR-0002 Rust control plane | Accepted | Q-17, Q-24 | Consistent; tenant model not defined | No change; Q-17 blocking G2 |
| ADR-0003 C/C++ boundary | Accepted | Q-08, Q-30 | Consistent; ABI pinning required | No change; ABI test per VPP upgrade |
| ADR-0004 IPC | Accepted | Q-10, Q-23 | Consistent; pipeline product not selected | No change |
| ADR-0005 Routing protocols | Accepted | Q-11, Q-18 | Consistent; native Rust engines are a large delivery risk | No change; conformance evidence required |
| ADR-0006 RIB/FIB sync | Accepted | Q-24 | Consistent; HA state model not complete | No change; Q-24 blocking G0 |
| ADR-0007 Subscriber state | Accepted | Q-05, Q-16, Q-24 | Consistent for process restart; RPO/RTO not stated | Clarify RPO/RTO dependency; Q-16 owner decision |
| ADR-0008 Session lookup | Accepted | Q-20, Q-24 | Consistent; IPv6 PD scale not tested | No change; Q-20 blocking G3 |
| ADR-0009 NAT architecture | Accepted | Q-02, Q-10, Q-23 | Architecture consistent; logging sufficiency unresolved | No change; Q-02 blocking G4/G6 |
| ADR-0010 PBA allocation | Accepted | Q-01, Q-02, Q-16, Q-24 | **Conflict of wording**: ADR says block records mandatory and per-flow optional; Q-02 says block/binding is not an approved compliance mode | Clarify that block logging is operationally mandatory, not legally sufficient; do not mark Q-02 resolved |
| ADR-0011 HQoS | Accepted | Q-14, Q-21, Q-22, Q-30 | Consistent; custom plugin and scale unproven | No change; Q-21/Q-22 remain blocking |
| ADR-0012 Memory allocator | Accepted | Q-14, Q-22 | Consistent; per-NUMA vs per-worker wording differs from MEMORY_OWNERSHIP | Clarify implementation wording; no ADR change |
| ADR-0013 NUMA/CPU isolation | Accepted | Q-14, Q-22 | Consistent; 36-worker assumption is not an ADR requirement | No ADR change; Q-14/Q-22 must resolve the exact worker map |
| ADR-0014 Logging pipeline | Accepted (revised) | Q-02, Q-10, Q-23, Q-30 | Architecture consistent; broker product not selected | No ADR change; Q-10/Q-23 blocking G0 |
| ADR-0015 Database/durable buffer | Accepted (revised) | Q-01, Q-04, Q-10, Q-16, Q-23 | Architecture consistent; product/retention/residency unresolved | No ADR change; Q-10/Q-23 blocking G0 |
| ADR-0016 CLI | Accepted | None | Consistent | No action |
| ADR-0017 Web/API | Accepted | None | Consistent | No action |
| ADR-0018 SNMP/telemetry | Accepted | Q-09, Q-25, Q-29 | Architecture consistent; PEN and time accuracy unresolved | No ADR change; Q-09 blocking G6 |
| ADR-0019 Security boundaries | Accepted | Q-04, Q-12, Q-27, Q-28 | Consistent; legal and firewall scope separated | No change |
| ADR-0020 Hardware offload | Accepted | Q-08, Q-22, Q-30 | Consistent; NIC/firmware matrix not validated | No change; Q-08/Q-22/Q-30 blocking G0 |
| ADR-0021 Single-node HA | Accepted (revised) | Q-05, Q-15, Q-16, Q-24 | **Conflict of status**: ADR selects single-node v1; Q-05 remains OPEN and blocking G0 | Owner must record ratification or revise the ADR; do not silently close Q-05 |
| ADR-0022 IPv6 scope | Accepted (revised) | Q-11, Q-19, Q-20, Q-29 | **Conflict of status**: ADR selects native dual-stack; Q-11 remains OPEN and blocking G3 | Owner must record ratification or revise the ADR; do not silently close Q-11 |
| ADR-0023 Firewall scope | Accepted (clarified) | Q-12 | Consistent: v1 stateless ACL; stateful firewall deferred | No change; Q-12 post-GA |

## 3. Accepted ADR with an unresolved conflicting question

### 3.1 ADR-0021 versus Q-05

ADR-0021 is accepted and states that v1 is single-node, with no inter-node synchronization and
re-authentication after node loss. Q-05 is still `OPEN — single-node is proposed, not an approved
product scope` and is `BLOCKING — G0 for v1 scope`.

This is not a technical contradiction: the ADR and the question describe the same posture. It is an
approval-record contradiction. Either:

- the Product Owner ratification that made ADR-0021 accepted also resolves Q-05, and the Q-05 record is
  missing; or
- ADR-0021 is accepted at architecture level but the product scope is not ratified, and Q-05 must remain
  open.

No automatic closure is allowed. The owner must record the ratification date, or ADR-0021 must be
reopened. Impact: G0 cannot close while a binding ADR and a blocking question disagree about whether the
scope is approved.

### 3.2 ADR-0022 versus Q-11

ADR-0022 is accepted and selects native dual-stack IPv6 plus the 464XLAT/NAT64/DNS64 transition subset.
Q-11 is still `OPEN — native dual-stack is proposed, not an approved product scope` and is blocking G3.

The same approval-record conflict applies. Q-19 (transition decomposition), Q-20 (IPv6 lifecycle/scale)
and Q-29 (RADIUS IPv6) remain genuinely open even if Q-11 is ratified. Ratifying Q-11 does not approve
the transition feature decomposition or the scale evidence.

### 3.3 ADR-0010 versus Q-02

ADR-0010 says "Log block allocation/release, not every flow; block + session records resolve outside
tuple to subscriber for the time window" and its Compliance consequence says "block records are
mandatory; per-flow logging remains optional." Q-02 says block/binding is the lab default, not an
approved compliance mode, and that Legal/Compliance plus Performance must decide per-flow versus
block/binding.

The ADR is correct about the operational logging model. It is not a legal sufficiency decision. The
wording "mandatory" should be read as "mandatory for PBA operation," not "mandatory for regulatory
compliance." A clarification is required; Q-02 remains open.

### 3.4 ADR-0014/0015 versus Q-10/Q-23

ADR-0014 and ADR-0015 select a broker abstraction with a Kafka-compatible interface, a mandatory local
WAL/spool for durability, and an optional broker. Q-10 selects the durable buffer product; Q-23 compares
native queues, WAL, broker and direct durable logging.

This is an architecture/product split, not a contradiction. The ADRs are binding on the interface and
the no-synchronous-write rule. Q-10 and Q-23 remain blocking G0 because no measured comparison exists.
Do not mark Q-10 resolved by ADR-0015.

## 4. Questions already resolved or effectively resolved by an ADR

| Question | ADR | Extent of resolution | What remains |
|---|---|---|---|
| Q-05 Multi-node HA posture | ADR-0021 | Single-node v1 and future HA principles are decided | Product ratification record; Q-24 state model; RPO/RTO |
| Q-11 IPv6 core scope | ADR-0022 | Native dual-stack core and transition subset are decided | Product ratification; Q-19/Q-20/Q-29 |
| Q-12 Stateful firewall roadmap | ADR-0023 | v1 stateless ACL only; stateful firewall deferred | Post-GA roadmap only |
| Q-10 Durable buffer architecture | ADR-0014/0015 | Broker abstraction, optional broker, mandatory WAL | Product selection and measured comparison |
| Q-23 Event pipeline architecture | ADR-0014/0015 | No synchronous write in the packet path; broker optional | Option comparison and selection |
| Q-09 SNMP architecture | ADR-0018 | Native SNMP agent is decided | IANA PEN registration; MIB evidence |

Q-05 and Q-11 are the only cases where an accepted ADR and a blocking question directly disagree about
approval status. The others are architecture decisions with unresolved implementation or owner inputs.

## 5. ADRs requiring revision or clarification

| ADR | Issue | Proposed change | Impact if not changed |
|---|---|---|---|
| ADR-0010 | "Block records mandatory" can be read as legal approval | Add "operational logging requirement; legal sufficiency is Q-02" | Q-02 appears resolved when it is not |
| ADR-0007 | 30 s checkpoint is stated, but RPO/RTO are not | Add a note that 30 s is the checkpoint interval, not an approved RPO | Failure recovery and backup targets remain ambiguous |
| ADR-0021 | Node-loss re-auth is stated, but VPP-only restart is not distinguished | Add "VPP restart with current checkpoint may avoid re-auth; node loss requires re-auth" | SYSTEM_ARCHITECTURE's stronger claim conflicts |
| ADR-0022 | Transition subset selected, but feature decomposition absent | Add a reference to Q-19 and keep transition features separate | Q-19 may be mistaken for approved |
| ADR-0013 | Worker count is not stated, but 36 is used elsewhere | Add "worker count is computed per CPU SKU; 36 is not portable" | 36-worker assumption leaks into sizing |
| ADR-0012 | Per-NUMA pool wording differs from MEMORY_OWNERSHIP | Clarify one pool per NUMA node with per-worker caches, or per-worker pools | Memory model and ownership rules diverge |

These are proposed changes only. No accepted ADR was edited.

## 6. Decisions requiring owner ratification

| Decision | Owner | Current record | Why ratification is required |
|---|---|---|---|
| Single-node v1 | Product/Architecture | ADR-0021 accepted; Q-05 open | Binding ADR and blocking question disagree |
| Native dual-stack IPv6 | Product/IPv6 | ADR-0022 accepted; Q-11 open | Binding ADR and blocking question disagree |
| Block/binding logging sufficiency | Legal/Compliance + Performance + Product | Q-02 open | ADR-0010 is operational, not legal |
| PTA retention | Legal/Compliance | Q-01 open | No legal input |
| Residency/encryption | Legal/Security | Q-04 open | No legal input |
| Time accuracy | Legal/Compliance + SRE | Q-25 open | No legal input |
| Metadata vs payload | Legal/Compliance | Q-26 open | No legal input |
| Legal hold | Legal/Compliance | Q-27 open | No legal input |
| Minimum sizing | Platform/Performance | Q-14 proposed | No study |
| Exact BOM/PCIe/NUMA | Platform | Q-22 proposed | No BOM |
| NIC/firmware support | Platform | Q-08/Q-30 proposed | No matrix |
| Upgrade/rollback | SRE/Product | Q-15 proposed | 10 minutes provisional |
| Backup RPO/RTO | SRE/Legal | Q-16 open | No approved objective |
| HA state model | Architecture/Product | Q-24 proposed | No approved matrix |
| RADIUS vendors | QA/Product | Q-18 open | No matrix |
| Tenant model | Product | Q-17 open | Single-operator assumption |

## 7. Missing or circular dependencies

### 7.1 Circular clusters

The following question sets are mutually dependent. They must be decided as a cluster, not as a strict
chain:

| Cluster | Questions | Why circular | Proposed sequence |
|---|---|---|---|
| Performance | Q-06, Q-07, Q-21, Q-22 | Each needs the definition, hardware and matrix of the others | Q-22 BOM -> Q-06/Q-07 definitions -> Q-21 matrix -> approval |
| HA | Q-05, Q-24, Q-15, Q-16 | Posture needs state model; state model needs posture and recovery targets | Q-05 posture -> Q-24 state model -> Q-15/Q-16 targets |
| Pipeline | Q-10, Q-23, Q-02 | Product selection needs comparison; comparison needs volume; volume needs logging decision | Q-02 volume -> Q-23 comparison -> Q-10 product |
| IPv6/AAA | Q-11, Q-18, Q-19, Q-20, Q-29 | Vendor matrix needs IPv6 cases; IPv6 cases need vendor matrix | Q-11 scope -> Q-19/Q-20/Q-29 cases -> Q-18 vendor execution |

### 7.2 Missing dependencies to add

| Question | Missing dependency | Why |
|---|---|---|
| Q-17 Tenant model | Q-04 residency/encryption, Q-24 state isolation | Tenant isolation affects key scope and state ownership |
| Q-18 RADIUS vendors | Q-29 IPv6 attributes | The vendor matrix must include IPv6 cases |
| Q-29 RADIUS IPv6 | Q-18 vendor matrix | IPv6 cases must run against the selected vendors |
| Q-24 HA state model | FAILURE_RECOVERY_MATRIX FR-01..FR-09 | State ownership must match the failure behavior |
| Q-14 Minimum sizing | RESOURCE_RECONCILIATION | The 64/77/96 GB model is an input to the sizing study |
| Q-21 Benchmark model | RESOURCE_RECONCILIATION | Memory and CPU feasibility bound the benchmark matrix |

These are joint dependencies. The existing entries already list some of them; the report records the
ones that are missing or circular.

## 8. Conclusion

The ADR set is internally coherent at the architecture level. The main consistency defects are approval
records, not design contradictions:

1. ADR-0021 and Q-05 disagree about whether single-node v1 is approved.
2. ADR-0022 and Q-11 disagree about whether native dual-stack IPv6 is approved.
3. ADR-0010's "mandatory" block logging is not a legal sufficiency decision; Q-02 remains open.
4. Q-10/Q-23 and the other clusters are circular if treated as a strict sequence.

No accepted ADR should be changed until the owner records a ratification or requests a revision. The
design is not implementation-ready; G0 remains blocked by the open questions listed in
`OPEN_QUESTIONS.md` section 6.

## 9. Related documents

- `OPEN_QUESTIONS.md`, `COMPLETENESS_MATRIX.md`, `DOCUMENTATION_VALIDATION.md`
- `../10-decisions/ADR_INDEX.md` and all ADRs
- `CROSS_DOCUMENT_FEASIBILITY_AUDIT.md`, `RESOURCE_RECONCILIATION.md`, `FAILURE_RECOVERY_MATRIX.md`
- `../04-dataplane/VPP_CAPABILITY_GAP_MATRIX.md`
