# CPU Budget

> Document ID: VROUTER-PF-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Reference platform

56 physical cores (2 x 28), SMT disabled for dataplane workers. The allocation below is the baseline;
`vrouter-hwprobe` computes a variant for smaller or larger systems.

## 2. Core allocation

| Range | Cores | Use | Isolation |
|---|---:|---|---|
| 0-1 | 2 | OS, systemd, interrupts, housekeeping | housekeeping |
| 2-4 | 3 | routing (RIB/FIB/BGP/OSPF/IS-IS/BFD) | cpuset |
| 5-7 | 3 | subscriber (PPPoE/IPoE/RADIUS/DHCP/pools) | cpuset |
| 8 | 1 | policy (NAT/QoS/ACL managers) | cpuset |
| 9 | 1 | config manager | cpuset |
| 10 | 1 | telemetry + health | cpuset |
| 11 | 1 | log collector | cpuset |
| 12-13 | 2 | API gateway | cpuset |
| 14-19 | 6 | databases (PostgreSQL, ClickHouse, broker candidate, VictoriaMetrics) | cpuset |
| 20-55 | 36 | dataplane workers | isolcpus, nohz_full |
| **Total** | **56** | | |

If databases are external, cores 14-19 are added to dataplane workers (42 workers).

## 3. Dataplane per-packet budget

At 100 Gbps per port per direction on the reference hardware and 64 B packets: 148.8 Mpps ingress.
With 36 workers, 4.13 Mpps per worker. At 2.7 GHz, that is ~654 cycles per packet for ingress
processing. With egress counted as a separate pass on the same worker, the per-direction allowance is
~327 cycles per packet; the stage budget below totals 290 cycles per pass, leaving ~37 cycles (~11%)
margin. This is a design budget, not a measured cycle count.

| Stage group | Budget (cycles/packet) | Notes |
|---|---:|---|
| RX + parse + L2 | 60 | vectorized, no allocation |
| Session lookup | 30 | one hash |
| ACL | 40 | multi-dimensional lookup |
| NAT | 50 | two hash lookups + checksum |
| FIB | 30 | Mtrie |
| QoS/HQoS | 50 | token bucket + DRR |
| Rewrite + TX | 30 | checksum offload |
| **Total** | **290** | fits the 64 B target with margin |

These are design budgets, not measured cycle counts. They are validated with `perf` and VPP node
counters in the benchmark plan.

## 4. Control-plane CPU budget

| Service | Steady-state cores | Peak cores | Peak trigger |
|---|---:|---:|---|
| Routing | 1.5 | 3 | BGP convergence, 10K prefixes |
| Subscriber | 1.5 | 3 | 2,000 session/s churn |
| Policy | 0.5 | 1 | 1,000 CoA/s |
| Config | 0.2 | 1 | 10K-object commit |
| Telemetry | 0.5 | 1 | 1 s sampling, 10K counters |
| Log | 0.5 | 1 | 50K events/s |
| API | 0.5 | 2 | 1,000 req/s |
| **Total** | **5.2** | **12** | |

Databases are budgeted separately: PostgreSQL 2 cores, ClickHouse 2, broker 1, VictoriaMetrics 1.

## 5. Interrupt and housekeeping

- NIC MSI-X vectors bound to cores 0-1.
- Timer interrupts excluded from worker cores via `nohz_full`.
- RCU callbacks offloaded to cores 0-1.
- Logging and telemetry writes never run on worker cores.

## 6. CPU frequency and power

- BIOS performance profile; Turbo enabled.
- C-states limited to C1 for worker cores; deeper C-states allowed for housekeeping.
- Power cap set to ensure sustained turbo under 70% load; thermal throttling is an alarm.
- Frequency scaling is disabled on worker cores.

## 7. Overload behavior

| Condition | Action |
|---|---|
| Worker > 90% for 10 s | Alarm; consider adding workers or reducing queues |
| Control plane > 80% for 60 s | Alarm; shed non-critical telemetry |
| API > 80% for 60 s | Rate-limit lower-priority clients |
| DB > 80% for 60 s | Throttle log ingestion, alarm |
| All cores saturated | Drop new sessions before dropping existing traffic |

## 8. Measurement plan

- `perf stat` per worker: cycles, instructions, cache misses, LLC misses.
- VPP node counters: clocks per packet per node.
- Control-plane: process CPU time via cgroup stats.
- 24-hour run at 70% load to detect leaks and thermal drift.
- Results recorded per build and hardware serial.

## 9. Related documents

- `PERFORMANCE_REQUIREMENTS.md`, `MEMORY_BUDGET.md`, `BENCHMARK_PLAN.md`
- `../04-dataplane/NUMA_DESIGN.md`
- `../10-decisions/ADR-0013.md`

---

## 10. Compact 28-physical-core appliance target (owner request; feasibility pending)

Separate from the existing 56-core reference profile: design study for a 1RU appliance with 28 physical
cores, 100,000 concurrent PPPoE/IPoE sessions, 40 Gbps subscriber-facing ingress + 40 Gbps egress
(80 Gbps aggregate), <=10% sustained total-server CPU objective (2.8 core-equivalents), and <=25%
peak objective (7 core-equivalents). These are unverified objectives, not guarantees.

CPU percentage is aggregate busy time across all 28 physical cores. Report total-server, per-core,
per-process/cgroup and per-worker utilization; a saturated worker hidden by a low average is a failure.
SMT state, effective frequency, thermal throttling, IRQ load and CPU steal must be reported separately.

**Feasibility warning:** 40G each direction with 64-byte frames plus 20 bytes preamble/SFD and IFG is
about 59.52 Mpps per direction, or 119.05 Mpps combined. At illustrative 2.7 GHz, 2.8 core-equivalents
allow only about 63.5 aggregate cycles per packet pass; 7 core-equivalents allow about 158.8. This is
not presumed sufficient for the full subscriber + FIB + NAT/CGNAT + firewall + bidirectional QoS path.
Recompute with the exact CPU SKU, frame accounting and NIC. Retain the requested objectives as targets,
but report infeasible combinations honestly and never substitute L3-only results for full-feature tests.

Core placement must be measured against exact CPU/socket/NUMA/PCIe/NIC topology. A candidate 2
housekeeping + 3 control/service + up to 23 dataplane cores is an experiment, not an approved map.
No per-packet heap allocation, blocking I/O, database/RADIUS call, synchronous logging, global lock or
unbounded queue. Use NUMA-local queues/mempools, batching, cache alignment, per-worker state/counters,
pre-resolved policy handles and bounded backpressure. Lock-free designs require correctness and
reclamation proofs.

Deadlock is a correctness failure, not a CPU metric: require zero deadlocks, permanent worker stalls,
starvation and unbounded queues. CPU <=25% is a separate peak objective. See
`EXTREME_CPU_OPTIMIZATION.md` and the compact-profile benchmark suite.


## 11. Confirmed compact CPU topology: 2 sockets x 14 physical cores

Owner clarification: the compact appliance has **28 physical cores total, arranged as two sockets with
14 physical cores per socket (2 x 14)**. This resolves the core-count/topology portion of Q-31. It does
not identify the exact CPU SKU, stepping, base/all-core frequency, cache size, memory configuration,
SMT policy, BIOS, or PCIe/NIC placement; those remain platform inputs.

| Topology item | Confirmed / required value |
|---|---|
| Physical sockets | 2 |
| Physical cores per socket | 14 |
| Total physical cores | 28 |
| NUMA expectation | Normally local-memory domains per socket; verify firmware/OS view |
| Logical CPUs | Record separately; do not count SMT siblings as physical cores |
| CPU numbering | Discover at boot; do not assume Linux CPU IDs map to socket/core IDs |
| NUMA memory | Record per-node capacity, channels, speed and population |
| PCIe/NIC locality | Discover per device and port; not yet specified |

For illustrative contiguous numbering only, socket 0 may appear as CPUs 0-13 and socket 1 as 14-27.
This is not a configuration guarantee. The hardware probe must read OS topology and PCI locality,
map physical cores separately from SMT siblings, and reject duplicate worker assignments.

The earlier 56-core reference allocation (2 x 28) remains a separate reference profile. It must not be
scaled by retaining its fixed six-core database allocation or 36-worker dataplane allocation. For the
28-core profile, 2 housekeeping + 3 control/service + up to 23 dataplane physical cores is an
experiment, not an approved affinity plan. Actual workers are constrained by local NIC queues,
control-plane placement, IRQ/RCU needs and memory bandwidth. If NIC ports attach to only one socket,
do not assume the other socket contributes equivalent line-rate workers without cross-socket cost.

The 10% and 25% objectives use all 28 physical cores as denominator (2.8 and 7.0 core-equivalents).
Report socket-local and per-worker utilization; an average cannot hide one saturated NUMA node.
