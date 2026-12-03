# Cross-Document Engineering Feasibility Audit

> Document ID: VROUTER-VAL-005 | Version: 0.1.0-audit | Status: Draft for owner review
> Phase: 4 | Last updated: 2026-12-03

**Verdict: the design baseline is not implementation-ready.** The audit found material inconsistencies
between the memory target, the CPU/NUMA worker model, the 200 Gbps measurement model, the failure
recovery claims, and the VPP capability assumptions. No implementation code exists, no benchmark record
exists, and no accepted ADR is modified by this report.

## 1. Scope and method

Reviewed:

- `00-overview`, `01-architecture`, `02-subsystems`, `03-interfaces`, `04-dataplane`, `05-performance`,
  `06-security`, `07-compliance`, `08-management`, `09-testing`, `10-decisions`, `11-implementation`,
  `12-validation`.
- All 23 accepted ADRs.
- All 30 open questions.
- The prior VROUTER-VAL-003 and VROUTER-VAL-004 audit records.

Method:

1. Reconstruct the arithmetic behind each resource and performance claim.
2. Compare the same quantity across documents.
3. Separate design budgets from measured results.
4. Separate architecture decisions from product, legal, hardware and vendor approvals.
5. Record every finding with evidence and a proposed disposition. Do not silently fix accepted ADRs.

## 2. Findings register

| ID | Severity | Finding | Evidence | Impact | Disposition |
|---|---|---|---|---|---|
| X-01 | Critical | 64 GB is treated as if it could host the 77 GB all-in-one stack | `PERFORMANCE_REQUIREMENTS.md` NFR-212; `MEMORY_BUDGET.md` section 1 | A 64 GB appliance cannot run the bundled stack; sizing and sales claims are wrong | Clarify 64 GB as runtime-only; require external DB or 128 GB for all-in-one |
| X-02 | High | 77 GB is a floor, not a ceiling; summed process peaks reach ~105 GB | `PROCESS_ARCHITECTURE.md` limits; `MEMORY_BUDGET.md` | 96 GB appliance ceiling is unsafe at peak; 128 GB is the credible baseline | Publish low/base/high model; measure peaks; Q-14 |
| X-03 | High | Hugepage count is 12 GB in the budget, 16 GB in boot args, 8 GB in hwcaps | `MEMORY_BUDGET.md`; `NUMA_DESIGN.md`; `HARDWARE_ABSTRACTION.md` | Jumbo and table sizing are inconsistent; startup may fail or over-reserve | Align to 16 GB (8 per node) or justify 12 GB; Q-22 |
| X-04 | Medium | Per-worker log ring memory is not assigned to a budget line | `QUEUE_DESIGN.md` 65,536 records; `MEMORY_BUDGET.md` 0.5 GB stats | 0.7-1.2 GB may be hidden in headroom; headroom is overstated | Assign ring memory to hugepages or log service; measure |
| X-05 | High | The 36-worker assumption is valid only for the 56-core 8280/8276; `NUMA_DESIGN` also uses a 14-core control profile with 34 workers, not the 20-core/28-worker profile | `CPU_BUDGET.md`; `SCALABILITY_MODEL.md`; `NUMA_DESIGN.md` | 48-core and smaller systems cannot meet the same targets; worker count is not fixed | Publish per-SKU worker tables and a fixed control-plane profile; Q-14/Q-22 |
| X-06 | Critical | A single 100G port at 64 B cannot be served by 18 local workers at the 290-cycle budget; `CPU_BUDGET`'s current map leaves only 8 workers on node 0 and 28 on node 1 | `CPU_BUDGET.md`; `SCALABILITY_MODEL.md` section 7 | Per-port T-01 target is not NUMA-local; requires a balanced map plus cross-node queues or a lower cycle budget | Define per-port vs aggregate test; measure cross-node; Q-06/Q-07/Q-21 |
| X-07 | High | One dual-port 100G NIC places both ports on one NUMA node | `HARDWARE_ABSTRACTION.md` NIC candidate; `NUMA_DESIGN.md` | Balanced 18/18 worker map cannot be fed locally; one node is remote | Require exact BOM; two single-port NICs or two cards for balance; Q-22 |
| X-08 | High | `SCALABILITY_MODEL.md` says 8.3 Mpps per queue is within a worker's capacity, while `CPU_BUDGET.md` budgets 4.13 Mpps | `SCALABILITY_MODEL.md` section 7; `CPU_BUDGET.md` section 3 | The 18-queue per-port plan is 2x over the design budget | Correct the claim or change the worker/queue model |
| X-09 | Medium | `hwcaps` example says 48 physical cores and 96 threads for a 2 x 28-core CPU | `HARDWARE_ABSTRACTION.md` section 2 | Topology discovery and worker map may be wrong | Correct to 56/112 or label the example as a different SKU |
| X-10 | High | `RX_TX_ARCHITECTURE.md` says a 2 x 100G configuration requires Gen3 x16 or better, while one Gen3 x16 carries only ~126 Gbps and cannot carry a 100G full-duplex port (200 Gbps total) or a 200G aggregate | `RX_TX_ARCHITECTURE.md` section 8; PCIe lane arithmetic; Q-22 | PCIe budget is contradictory; per-port full-duplex 100G and 2 x 100G full duplex may be unachievable on R640 Gen3 | State per-port vs full-duplex PCIe requirement; Q-22 |
| X-11 | High | Failure recovery is missing a full matrix; `SYSTEM_ARCHITECTURE.md` claims no re-auth after losing all VPP state, while ADR-0021 expects re-auth after node loss | `SYSTEM_ARCHITECTURE.md` section 6; `ADR-0021.md`; `PPPOE.md` | Recovery, RPO/RTO and re-auth promises are inconsistent | Use `FAILURE_RECOVERY_MATRIX.md`; correct the stronger claim |
| X-12 | Medium | `PERFORMANCE_REQUIREMENTS.md` still contains a stale warning that its pps targets are inconsistent, although the table was corrected | `PERFORMANCE_REQUIREMENTS.md` section 4 | Readers may distrust a correct table or miss that it is still unverified | Replace warning with "corrected arithmetic, unverified" |
| X-13 | Medium | T-08 and T-14 appear to describe the same 200 Gbps aggregate IMIX case | `PERFORMANCE_REQUIREMENTS.md` section 4 | Duplicate tests or ambiguous pass criteria | Define the difference or merge |
| X-14 | Low | The IMIX average packet size is not stated, so pps cannot be independently checked | `PERFORMANCE_REQUIREMENTS.md` section 4; `BENCHMARK_PLAN.md` section 4 | Reviewers cannot verify the IMIX pps | State average frame size and pps at 100G |
| X-15 | High | VPP is assumed to provide more BNG capability than it does | `ADR-0001.md`; `PPPOE.md`; `IPOE.md`; `HQOS.md`; `PBA.md` | Custom plugin effort and schedule are underestimated | Use `VPP_CAPABILITY_GAP_MATRIX.md`; Q-30 |
| X-16 | High | ADR-0021 and ADR-0022 are accepted, but Q-05 and Q-11 remain OPEN and blocking | `ADR-0021.md`; `ADR-0022.md`; `OPEN_QUESTIONS.md` | Approval record is contradictory; G0/G3 cannot close cleanly | Owner ratification or ADR reopen; no silent closure |
| X-17 | Medium | ADR-0010 says block logging is mandatory, while Q-02 says block/binding is not an approved compliance mode | `ADR-0010.md`; `OPEN_QUESTIONS.md` Q-02 | Operational requirement is confused with legal sufficiency | Clarify ADR wording; Q-02 remains open |
| X-18 | Medium | Q-10/Q-23, Q-05/Q-24, Q-06/Q-07/Q-21 and Q-18/Q-29 are circular if treated as strict dependencies | `OPEN_QUESTIONS.md` detailed entries | Decision sequencing is unclear | Decide as clusters; add sequencing note |
| X-19 | High | Process memory limits sum to more than the 77 GB planning estimate | `PROCESS_ARCHITECTURE.md` section 5; `MEMORY_BUDGET.md` | 77 GB cannot be used as a hard cap | Publish limits vs steady state; Q-14 |
| X-20 | Critical | No measured evidence exists for 100K sessions, 4M NAT sessions, 400K QoS queues, 148.8 Mpps, or 200 Gbps | `BENCHMARK_PLAN.md`; `PERFORMANCE_REQUIREMENTS.md` | All scale and performance claims remain unverified | Execute benchmarks; no marketing claim |

## 3. CPU and NUMA feasibility

### 3.1 Candidate R640 CPU configurations

The R640 supports two Intel Xeon Scalable sockets. The following are candidate configurations for the
sizing study, not a support commitment. Exact SKU, BIOS, microcode, DIMM population and R640 compatibility
must be validated by Platform.

| CPU | Cores/socket | Physical cores | Threads (SMT on) | Base GHz | TDP | Memory channels/socket | Role |
|---|---:|---:|---:|---:|---:|---:|---|
| Xeon Platinum 8280 | 28 | 56 | 112 | 2.7 | 205 W | 6 | Reference baseline |
| Xeon Platinum 8276 | 28 | 56 | 112 | 2.7 | 165 W | 6 | Lower-power 28-core candidate |
| Xeon Gold 6252 | 24 | 48 | 96 | 2.1 | 150 W | 6 | 48-core candidate |
| Xeon Gold 6248 | 20 | 40 | 80 | 2.5 | 150 W | 6 | 40-core candidate |
| Xeon Silver 4214 | 12 | 24 | 48 | 2.2 | 85 W | 6 | Small deployment candidate |

SMT is disabled for dataplane workers. It may be enabled for control-plane threads, but the allocation
tables below count physical cores, not threads.

### 3.2 Worker count per CPU

The 290-cycle per-pass budget from `CPU_BUDGET.md` is used. At 2 passes per packet (ingress and egress),
the per-packet budget is 580 cycles. The maximum packet rate per worker is:

```text
pps_per_worker = base_ghz x 1e9 / 580
```

| CPU | Physical cores | Non-worker cores | Workers | Max Mpps/worker | Max 64 B ingress | Max 64 B Gbps | 100G per port feasible with local workers? |
|---|---:|---:|---:|---:|---:|---:|---|
| 8280 | 56 | 20 | 36 | 4.66 | 167.6 Mpps | 112.6 Gbps | No for one port on one node; yes only if queues span nodes |
| 8276 | 56 | 20 | 36 | 4.66 | 167.6 Mpps | 112.6 Gbps | Same |
| 6252 | 48 | 20 | 28 | 3.62 | 101.4 Mpps | 68.1 Gbps | No |
| 6248 | 40 | 20 | 20 | 4.31 | 86.2 Mpps | 57.9 Gbps | No |
| 4214 | 24 | 20 | 4 | 3.79 | 15.2 Mpps | 10.2 Gbps | No |

The 20 non-worker cores are the `CPU_BUDGET.md` allocation: 2 OS/IRQ, 3 routing, 3 subscriber, 1 policy,
1 config, 1 telemetry, 1 log, 2 API, 6 database. `NUMA_DESIGN.md` uses a different example: 2 x 24 cores,
14 non-worker cores and 34 workers (18 + 16). The control-plane profile is therefore not fixed across
documents. It must be defined per SKU before the worker count is used in a performance claim. Smaller
systems need a reduced control-plane profile; otherwise the 24-core CPU leaves only 4 workers. Even with
12 non-worker cores, the 4214 has 12 workers and about 45.5 Mpps / 30.6 Gbps at 64 B, not 100G.

**Conclusion:** the 36-worker assumption is a property of the 56-core 8280/8276 with 20 non-worker
cores. It is not portable to 48-, 40- or 24-core configurations. `SCALABILITY_MODEL.md` must publish a
per-SKU curve, not one 36-worker curve.

### 3.3 Physical core map for the 56-core baseline

A balanced map needs 10 non-worker cores on each NUMA node. The exact Linux core numbers depend on
`lscpu -e`; the map below is a planning example, not a hardware fact.

| NUMA node | Cores | Non-worker allocation | Workers | NIC/port | Memory |
|---|---|---:|---:|---|---|
| Node 0 | 0-27 | 2 OS/IRQ, 3 routing, 3 subscriber, 1 policy, 1 config = 10 | 18 (10-27) | Port 0, local PCIe root | Local DIMMs |
| Node 1 | 28-55 | 1 telemetry, 1 log, 2 API, 6 database = 10 | 18 (38-55) | Port 1, local PCIe root | Local DIMMs |
| **Total** | **56** | **20** | **36** | | |

This map assumes one 100G port per NUMA node and the database on node 1. If the NVMe backplane or the
NIC slots are attached to the other node, the map changes. `vrouter-hwprobe` must publish the real map;
the design must not hard-code these numbers.

The current `CPU_BUDGET.md` map is not balanced: it places all 20 non-worker cores on node 0, so workers
20-27 are 8 on node 0 and 28 on node 1. The 18/18 map above is a proposed correction, not an applied
edit. With the current map, a node-0 port has only 8 local workers.

### 3.4 The per-port 100G problem

At 64 B, one 100G port needs 148.81 Mpps ingress. With 18 local workers and a 4.66 Mpps/worker ceiling,
the port can carry only:

```text
18 x 4.66 = 83.9 Mpps = 56.4 Gbps
```

With the current `CPU_BUDGET` map, node 0 has only 8 workers, so the same port can carry only:

```text
8 x 4.66 = 37.3 Mpps = 25.1 Gbps
```

To reach 148.81 Mpps with 18 workers, each worker must do 8.27 Mpps, which is 326 cycles per packet
total, or 163 cycles per pass. That is 44% below the 290-cycle design budget. It is not credible without
a new measured per-packet budget.

Therefore:

- A single 100G port at 64 B cannot be served by 18 node-local workers at the stated budget.
- The 36-worker total can serve 100G aggregate only if the port's queues are spread across both NUMA
  nodes, which introduces cross-node memory/PCIe access.
- `NUMA_DESIGN.md` says "if a port's node has insufficient cores, queue count is reduced rather than
  crossing nodes." That rule caps a node-local port at about 56 Gbps at 64 B, not 100G.
- The per-port T-01 target and the NUMA-local rule cannot both be true at 64 B.

This is the most important CPU/NUMA finding. It does not invalidate the 200 Gbps aggregate target
(100G in + 100G out), which can use both nodes. It invalidates the assumption that each port can be
tested at 100G with only its local workers.

### 3.5 NIC-to-NUMA placement

| BOM | Port placement | Worker placement | Consequence |
|---|---|---|---|
| Two single-port 100G NICs, one per node | Port 0 on node 0, port 1 on node 1 | 18 workers per node | Balanced, but each port is capped at ~56 Gbps at 64 B with local workers |
| One dual-port 100G NIC on node 0 | Both ports on node 0 | Node 0 workers local; node 1 workers remote or idle | Balanced 18/18 map invalid; both ports share one PCIe root and one NUMA node |
| Two dual-port 100G NICs, one per node | Two ports per node | 18 workers per node | More ports, lower per-port rate at 64 B; 200G aggregate can be spread |
| One dual-port NIC, all workers on its node | Both ports on one node | At most 26 workers after OS reserve on a 28-core socket | 26 x 4.66 = 121 Mpps = 81 Gbps, still below one 100G port at 64 B |

A single dual-port NIC is the worst case for the 36-worker assumption. The BOM must state whether
"2 x 100G" means two single-port NICs or one dual-port NIC; the NUMA and PCIe consequences are different.

### 3.6 RX/TX queue mapping

| Item | Planning value | Note |
|---|---:|---|
| Workers per node | 18 | 56-core baseline |
| RX queues per port | 18 | One per local worker |
| TX queues per port | 18 | One per local worker |
| RSS indirection entries | 18 | Power-of-two table with 18 active entries |
| Packets per queue at 100G, 64 B | 8.27 Mpps | Above the 4.66 Mpps design ceiling |
| Packets per queue at 56 Gbps, 64 B | 4.66 Mpps | At the design ceiling |

The queue plan is internally inconsistent with the per-port target. A 36-queue per-port plan would
require workers on both nodes, which is a cross-NUMA design. A 72-queue plan would need more workers
than the 56-core CPU provides at the 290-cycle budget.


### 3.7 PCIe bandwidth

PCIe bandwidth is a separate bottleneck from CPU and NUMA. The R640 reference platform is PCIe 3.0.

| Link | Effective bandwidth | Note |
|---|---:|---|
| PCIe 3.0 x8 | ~63 Gbps | One 100G direction is not sustainable |
| PCIe 3.0 x16 | ~126 Gbps | One 100G direction plus headroom; not 200G |
| PCIe 4.0 x8 | ~126 Gbps | Same as Gen3 x16 |
| PCIe 4.0 x16 | ~252 Gbps | Can carry one 100G full-duplex port or a 200G aggregate |

| Traffic case | Total bandwidth | Minimum link on Gen3 | Feasible on R640 Gen3? |
|---|---:|---|---|
| 100G one direction | ~100 Gbps | 1 x Gen3 x16 | Yes, with headroom |
| 100G full duplex on one port | ~200 Gbps | 2 x Gen3 x16 or 1 x Gen4 x16 | No on one slot; one dual-port card on one x16 cannot do it |
| 200G aggregate (100G in + 100G out) | ~200 Gbps | 2 x Gen3 x16 or 1 x Gen4 x16 | Yes only with two x16 slots or a Gen4 card |
| 2 x 100G full duplex | ~400 Gbps | 4 x Gen3 x16 or 2 x Gen4 x16 | No on the R640 Gen3 slot budget |

`RX_TX_ARCHITECTURE.md` says a 2 x 100G configuration requires "Gen3 x16 or better." That is not
sufficient for 2 x 100G full duplex. It is also not sufficient for a single 100G full-duplex port. The
document must state which case it means. Q-22's statement that one Gen3 x16 can carry "one 100G
full-duplex port or a 200G aggregate" is also too optimistic at 200 Gbps total; one Gen3 x16 is about
126 Gbps.

Consequences:

- The reference R640 can support the 200G aggregate design point only with two Gen3 x16 slots, one per
  100G direction or one per single-port NIC.
- A single dual-port 100G NIC in one Gen3 x16 slot cannot run both ports at 100G full duplex. It is
  limited to roughly 126 Gbps total, less than one 100G full-duplex port.
- The 2 x 100G full-duplex 400G stretch target is not measurable on the R640 Gen3 reference. It needs
  PCIe 4.0 or a different platform. The documents already label it a stretch target; they must also say
  it is outside the reference platform.
- The exact slot/riser map and link width must be in the BOM (Q-22). A x16 slot that trains at x8 halves
  the budget.


## 4. 200 Gbps measurement consistency

### 4.1 Definitions that must be used

| Term | Definition | 64 B packet rate | 64 B pass rate | Workers at 4.13 Mpps packets |
|---|---|---:|---:|---:|
| 100G ingress + 100G egress | One direction in, one direction out; 200G aggregate | 148.81 Mpps ingress | 297.6 Mpps passes | 36 |
| Two 100G ports full duplex | 200G ingress + 200G egress; 400G aggregate | 297.6 Mpps ingress | 595.2 Mpps passes | 72 |
| Unidirectional | One port, one direction; state the port count | 148.81 Mpps per 100G port | 148.81 Mpps passes per port | 36 per port |
| Bidirectional | Both directions on the named port or pair | 148.81 Mpps each direction | 297.6 Mpps passes | 36 for one port pair |
| Aggregate | Sum of named ports and directions; state whether ingress and egress are both counted | depends on mix | depends on mix | depends on mix |
| Per-port PPS | One port, one direction, named frame size | 148.81 Mpps at 64 B | 148.81 Mpps passes | 36 for that port |

The 36-worker design point is exactly the 100G ingress + 100G egress case at 64 B. It is not the
two-port full-duplex case. The 400G aggregate case needs 72 workers at the same per-worker budget and is
correctly labeled a stretch target, not v1.

The 4.13 Mpps figure is the design target at 654 cycles per packet (327 per pass). The 4.66 Mpps figure
in section 3.2 is the arithmetic ceiling at 580 cycles per packet (290 per pass). The 36-worker design
point uses 4.13 Mpps; the ceiling is not a measured result and is not a second target.

### 4.2 Test-by-test consistency

| Test | Current definition | Problem | Required clarification |
|---|---|---|---|
| T-01 | 100 Gbps per port per direction, 64 B | Ambiguous whether one port or both ports are active, and whether the same port carries both directions; local workers cannot reach 100G full duplex | State port count, direction (ingress, egress, or full duplex), and which port carries egress |
| T-01A | Aggregate across all ports, both directions | Good, but no expected pps | State measured only; do not infer from T-01 |
| T-02..T-07 | Per-port 100G at 128-9000 B | Same one-port/two-port ambiguity | State port count and direction |
| T-08 | IMIX 1:1, 200G aggregate (100G in + 100G out) | Definition is correct | Keep |
| T-09..T-12 | NAT/CGNAT/HQoS/logging at 200G aggregate | Feature mix lowers throughput; target may be unreachable | Mark as measured, not guaranteed |
| T-13 | 100K sessions, 100G aggregate (50G in + 50G out) | Different from 200G aggregate; easy to misread | Keep the 50/50 split explicit |
| T-14 | Bidirectional IMIX 1:1, 200G aggregate (100G in + 100G out) | Appears identical to T-08 | Define difference or merge |
| T-15 | Mixed 64/512/1500, 200G aggregate | Good, but average packet size not stated | Add average frame size and pps |

### 4.3 Packet-size arithmetic

Formula: `pps = rate_bps / ((frame_bytes + 20) x 8)` for L2 frame plus preamble/IFG.

| L2 frame | 100G Mpps | 200G Mpps | Note |
|---:|---:|---:|---|
| 64 | 148.81 | 297.62 | Minimum Ethernet frame |
| 128 | 84.46 | 168.92 | |
| 256 | 45.29 | 90.58 | |
| 512 | 23.50 | 46.99 | |
| 1024 | 11.97 | 23.95 | |
| 1500 | 8.22 | 16.45 | L2 frame; 1518 with VLAN gives 8.13 |
| 9000 | 1.386 | 2.772 | Jumbo |

The corrected tables in `PERFORMANCE_REQUIREMENTS.md` and `BENCHMARK_PLAN.md` match this arithmetic.
The stale warning in `PERFORMANCE_REQUIREMENTS.md` section 4 does not.

### 4.4 IMIX arithmetic

The IMIX profile is 28% 64 B, 16% 128 B, 16% 256 B, 10% 512 B, 10% 1024 B, 20% 1500 B by packet count.

```text
average_frame = 0.28x64 + 0.16x128 + 0.16x256 + 0.10x512 + 0.10x1024 + 0.20x1500
              = 532.96 B
pps at 100G  = 100e9 / ((532.96 + 20) x 8)
              = 22.60 Mpps
```

At 200G aggregate (100G in + 100G out), the total pass rate is about 45.2 Mpps. The 36-worker packet
capacity is 148.8 Mpps packets, so IMIX is not the limiting case; 64 B is. The documents should state
the average frame size so this can be checked without recomputing the profile.

### 4.5 Basic L3 versus feature workloads

| Workload | Target class | Evidence |
|---|---|---|
| Basic L3 IPv4/IPv6 | T-01..T-08 | None |
| NAT44 | T-09 | None; feature cost unknown |
| CGNAT/PBA | T-10 | None; block allocation and logging cost unknown |
| HQoS 4 classes | T-11 | None; 15% overhead is a budget, not a measurement |
| CGNAT + logging | T-12 | None; 50K events/s and 0.01% loss are targets |
| 100K sessions | T-13 | None |
| Combined | T-15 | None |

No feature workload may inherit the basic L3 result. The documents already say this in places, but the
target table can still be read as a single ladder. The audit recommends a separate "measured" column
that starts empty.

## 5. Memory and resource findings

See `RESOURCE_RECONCILIATION.md` for the full model. Key conclusions:

- 64 GB is a runtime-only target. The all-in-one stack is ~79 GB steady and ~105 GB at summed peak.
- 77 GB is a floor, not a cap. It omits VPP non-hugepage memory and does not assign the log rings.
- 96 GB is below the summed peak. It may work with serialized peaks, but that is unproven.
- 128 GB installed is the credible all-in-one baseline.
- Hugepages are inconsistent at 12 GB, 16 GB and 8 GB. Jumbo needs 8 GB per node.
- Per-worker log rings may consume 0.7-1.2 GB that is not assigned.

## 6. Failure and recovery findings

See `FAILURE_RECOVERY_MATRIX.md`. Key conclusions:

- Subscriber, routing and policy crashes preserve forwarding; state freshness depends on the 30 s
  checkpoint.
- VPP crash stops forwarding; sessions and NAT/PBA are rebuilt from control-plane state, with up to 30 s
  of loss.
- PostgreSQL crash preserves forwarding; new sessions and leases may fail closed; accounting spools.
- Single disk failure should survive under RAID-1; double disk failure is a power-loss-class outage.
- Power loss and kernel panic require re-authentication for sessions not in the checkpoint.
- `SYSTEM_ARCHITECTURE.md`'s "no re-auth after losing all VPP state" is too strong for node loss.
- ADR-0021 is consistent with power-loss re-auth; it is not a zero-loss guarantee.

## 7. VPP capability findings

See `VPP_CAPABILITY_GAP_MATRIX.md`. Key conclusions:

- VPP is not a BRAS. PPPoE, IPoE, subscriber lookup, RADIUS policy and DHCP lease ownership are custom.
- PBA is not a VPP NAT44 feature; `bng-pba` is custom.
- HQoS at 100K x 4 is custom; `rte_sched` limits are not proven.
- ACL scale at 10K entries x 1K ACLs x 100K attachments is unproven.
- BGP/OSPF/IS-IS are Rust engines, not VPP.
- IPv6 NAT64 is native; DNS64 and 464XLAT integration are custom.
- IPFIX is an export mechanism, not a compliance log.
- VPP plugin ABI and DPDK PMD pinning are the highest upgrade risks.

## 8. ADR and open-question findings

See `ADR_CONSISTENCY_REPORT.md`. Key conclusions:

- ADR-0021 and Q-05 disagree about approval status, not design.
- ADR-0022 and Q-11 disagree about approval status, not design.
- ADR-0010's "mandatory" block logging is operational, not legal; Q-02 remains open.
- Q-10/Q-23 and other clusters are circular if treated as strict sequences.
- No accepted ADR should be changed without a proposed revision and impact statement.

## 9. Corrections required in existing documents

These are proposed corrections. They are not applied in this audit, except where a separate edit is
explicitly recorded.

| Document | Correction | Reason |
|---|---|---|
| `PERFORMANCE_REQUIREMENTS.md` section 4 | Replace stale "pps targets inconsistent" warning with "corrected arithmetic, unverified" | X-12 |
| `PERFORMANCE_REQUIREMENTS.md` section 11 | Change "1M NAT" to "4M NAT" | Resource ceiling typo |
| `SCALABILITY_MODEL.md` section 7 | Replace "8.3 Mpps per queue is within capacity" with the 4.66 Mpps budget and the per-port limitation | X-08 |
| `SCALABILITY_MODEL.md` section 2 | State that 36 workers is 56-core-only | X-05 |
| `HARDWARE_ABSTRACTION.md` section 2 | Correct `physical_cores: 48` / `threads: 96` or label the example as a different SKU | X-09 |
| `HARDWARE_ABSTRACTION.md` section 6 | State dual-port vs single-port NUMA consequences | X-07 |
| `RX_TX_ARCHITECTURE.md` section 8 | State per-port vs full-duplex PCIe requirement | X-10 |
| `NUMA_DESIGN.md` section 6 | Align `hugepages=16` with `MEMORY_BUDGET.md` 12 GB or explain the difference | X-03 |
| `MEMORY_BUDGET.md` section 1 | Add VPP non-hugepage memory and log-ring assignment | X-02/X-04 |
| `SYSTEM_ARCHITECTURE.md` section 6 | Qualify "no re-auth after losing all VPP state" | X-11 |
| `PPPOE.md` section 11 | Distinguish VPP-only restart from node loss | X-11 |
| `ADR-0010.md` | Clarify "mandatory" as operational, not legal | X-17 |
| `ADR-0007.md` | Add checkpoint interval vs RPO distinction | X-11 |

## 10. Remaining blockers and owner approvals

### 10.1 Blocking questions

G0 remains blocked by:

- Q-05 single-node v1 scope and ratification
- Q-08 NIC support
- Q-10 durable buffer product
- Q-14 minimum sizing
- Q-22 exact BOM/PCIe/NUMA
- Q-23 pipeline comparison
- Q-24 state ownership and recovery matrix

G1/G7 remain blocked by Q-21 (benchmark model) and Q-06/Q-07 (measurement basis). G3 remains blocked by
Q-11, Q-18, Q-19, Q-20 and Q-29. G4/G6 remain blocked by Q-01, Q-02, Q-04, Q-25, Q-26 and Q-27. G8
remains blocked by Q-15. Q-09 remains blocking for SNMP at G6.

### 10.2 Owner approvals

| Owner | Questions |
|---|---|
| Product/Architecture | Q-05, Q-24 |
| Product | Q-11, Q-12, Q-13, Q-17 |
| Legal/Compliance | Q-01, Q-04, Q-25, Q-26, Q-27, Q-28 |
| Legal/Compliance + Performance + Product | Q-02 |
| Platform | Q-08, Q-09, Q-22, Q-30 |
| Platform/Performance | Q-14 |
| SRE/Product | Q-15 |
| SRE/Legal | Q-16 |
| QA/Product | Q-18 |
| Product/IPv6 | Q-19 |
| Subscriber/AAA | Q-29 |
| Performance/QA | Q-06, Q-07, Q-21 |
| Architecture | Q-10, Q-23 |

### 10.3 What is not approved

- No minimum hardware configuration.
- No 64 GB all-in-one appliance.
- No 200 Gbps achieved result.
- No 100K-session or 4M-NAT measured result.
- No PTA compliance claim.
- No multi-node HA claim.
- No stateful firewall claim.
- No supported NIC or firmware list.
- No implementation readiness.

## 11. Related documents

- `RESOURCE_RECONCILIATION.md`
- `../01-architecture/FAILURE_RECOVERY_MATRIX.md`
- `../04-dataplane/VPP_CAPABILITY_GAP_MATRIX.md`
- `ADR_CONSISTENCY_REPORT.md`
- `OPEN_QUESTIONS.md`, `COMPLETENESS_MATRIX.md`, `DOCUMENTATION_VALIDATION.md`
- `../05-performance/MEMORY_BUDGET.md`, `CPU_BUDGET.md`, `PERFORMANCE_REQUIREMENTS.md`, `BENCHMARK_PLAN.md`, `SCALABILITY_MODEL.md`
