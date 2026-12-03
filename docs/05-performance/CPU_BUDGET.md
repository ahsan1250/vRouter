# CPU Budget

> Document ID: VROUTER-PF-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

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
