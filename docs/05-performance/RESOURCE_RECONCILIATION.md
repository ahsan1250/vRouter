# Resource Reconciliation

> Document ID: VROUTER-PF-006 | Version: 0.1.0-audit | Status: Draft for owner review
> Phase: 4 | Last updated: 2026-12-03

**This is a planning reconciliation, not a measurement report.** Every number below is a budget,
derived from the existing design documents and arithmetic. No process RSS, hugepage usage, or database
peak has been measured. The model does not assert a supported minimum configuration.

## 1. The four different memory numbers

The repository currently uses four memory numbers for different scopes. They are not interchangeable.

| Number | Source | Scope | What it actually means |
|---:|---|---|---|
| 64 GB | `PERFORMANCE_REQUIREMENTS.md` NFR-212 | vRouter runtime only, excluding analytics DB | A ceiling for the runtime, not the appliance |
| 77 GB | `MEMORY_BUDGET.md` section 1 | All-in-one appliance with PostgreSQL, ClickHouse, broker and VictoriaMetrics | A planning estimate, not a supported minimum or a hard cap |
| 96 GB | `PERFORMANCE_REQUIREMENTS.md` section 11 | Total appliance including DB, with 128 GB installed | A ceiling that is only safe if peak overlap is controlled |
| 128 GB | Reference R640 | Installed memory | A measurement baseline, not a minimum |

The 64 GB target and the 77 GB all-in-one estimate answer different questions. A 64 GB appliance cannot
host the 77 GB all-in-one stack. A 64 GB runtime can fit only when the database and monitoring stack are
external, and even then it is tight at peak or with jumbo frames.

## 2. Reconciliation summary

| Case | Steady planning | Summed peak | Verdict |
|---|---:|---:|---|
| Runtime only, external DB/monitoring, 2 KB buffers | ~47 GB | ~61 GB | Fits 64 GB at steady; 3 GB margin at summed peak |
| Runtime only, jumbo 9 KB buffers | ~51 GB | ~65 GB | Does not fit 64 GB at summed peak |
| All-in-one, 2 KB buffers | ~79 GB | ~105 GB | 64 GB impossible; 77 GB understated; 96 GB unsafe at summed peak |
| All-in-one, jumbo 9 KB buffers | ~83 GB | ~109 GB | 128 GB installed is the only credible baseline |

The 77 GB estimate becomes ~79 GB as soon as VPP non-hugepage memory is counted separately from the
12 GB hugepage reservation. The summed peak is not a measured simultaneous peak; it is the sum of
per-process ceilings and is used to show why 96 GB cannot be treated as a guaranteed ceiling.

## 3. All-in-one memory model

| Component | Steady (GB) | Peak (GB) | Basis |
|---|---:|---:|---|
| OS, kernel, systemd, journald, page tables | 4 | 6 | 4 GB is a minimum; 6 GB is recommended for 56 cores and 128 GB |
| VPP 1 GB hugepages | 12 | 16 | 6 or 8 pages per NUMA node; see section 6 |
| VPP non-hugepage memory | 2 | 4 | Code, plugins, VPP main heap, stats, API, transient allocations |
| Routing service | 4 | 4 | RIB ~0.95 GB plus 4x transient headroom |
| Subscriber service | 6 | 8 | 100K sessions ~0.64 GB plus churn, CoA, checkpoints |
| Policy service | 4 | 4 | NAT ~0.8 GB, QoS/ACL, allocation metadata, headroom |
| Config service | 1 | 1 | Candidate/running/startup, history, commit journal |
| Telemetry service | 1 | 2 | Counter cache, alarms, aggregation |
| Log service | 2 | 4 | Collector buffers, spool metadata, indexes |
| API gateway | 1 | 2 | TLS, sessions, request buffers |
| Failure and fragmentation headroom | 10 | 10 | Bursts, CoA, restart, allocator fragmentation |
| **Runtime subtotal** | **47** | **61** | Excludes database and monitoring |
| PostgreSQL | 8 | 16 | Shared buffers, WAL, connections, maintenance |
| ClickHouse | 12 | 16 | Working set, caches, merges |
| Broker (Redpanda/Kafka candidate) | 8 | 8 | Page cache plus process heap |
| VictoriaMetrics | 4 | 4 | Cache plus working set |
| **Database/monitoring subtotal** | **32** | **44** | Externalisable |
| **All-in-one total** | **79** | **105** | Sum of ceilings, not a measured simultaneous peak |

### 3.1 Why 77 GB is not a safe ceiling

`MEMORY_BUDGET.md` reaches 77 GB as 45 GB runtime plus 32 GB database/monitoring. The 45 GB runtime
does not separately show VPP non-hugepage memory; adding the 2 GB steady allowance produces 79 GB.
Two further costs are not clearly assigned:

- Per-worker log rings: 65,536 records x 36 workers x 300 B is about 708 MB, or about 1.2 GB at 512 B
  per record. `MEMORY_BUDGET.md` includes only 0.5 GB of VPP "stats and metadata"; the ring location is
  not stated. If the rings are in hugepages, the 12 GB hugepage line is understated.
- OS reserve above 4 GB, kdump reserve, and page tables for a 128 GB system.

The 10 GB headroom is the only place these costs currently fit. That reduces the headroom available for
fragmentation, CoA bursts, checkpoint I/O, and restart transients.

## 4. External database and monitoring model

| Deployment | Appliance steady | Appliance peak | External host planning | Verdict |
|---|---:|---:|---:|---|
| All DB and monitoring external | 47 GB | 61 GB | 41-58 GB | 64 GB appliance fits at steady; peak is tight; jumbo fails |
| PostgreSQL local, analytics external | 55 GB | 77 GB | 25-33 GB | 64 GB appliance fails at peak |
| Analytics external only | 75 GB | 101 GB | 8-12 GB | 96 GB appliance fails at summed peak |
| All-in-one | 79 GB | 105 GB | none | 128 GB installed is the credible baseline |

The external host estimate includes its own OS reserve (4-6 GB) and 10-15% headroom. It is a planning
range, not a vendor sizing result.

## 5. Per-process steady state and peak

| Process | Steady (GB) | Peak/limit (GB) | Basis |
|---|---:|---:|---|
| `vrouter-dp` | 14 | 20 | 12 GB hugepages + 2 GB non-huge; 16 GB hugepages + 4 GB at peak |
| `vrouter-routing` | 4 | 4 | cgroup limit; RIB and protocol transients |
| `vrouter-subscriber` | 6 | 8 | 100K sessions, RADIUS, checkpoints |
| `vrouter-policy` | 4 | 4 | NAT, QoS, ACL objects |
| `vrouter-config` | 0.5 | 0.5 | Process limit is 512 MB |
| `vrouter-telemetry` | 1 | 2 | Counter cache and aggregation |
| `vrouter-log` | 2 | 4 | Collector, spool metadata, indexes |
| `vrouter-api` | 1 | 2 | TLS and request buffers |
| PostgreSQL | 8 | 16 | cgroup limit |
| ClickHouse | 12 | 16 | cgroup limit |
| Broker | 8 | 8 | cgroup limit |
| VictoriaMetrics | 4 | 4 | Not listed in `PROCESS_ARCHITECTURE.md`; must be added |
| **Process subtotal** | **64.5** | **88.5** | |
| OS reserve | 4 | 6 | |
| Headroom | 10 | 10 | |
| **Grand total** | **78.5** | **104.5** | Rounded to 79/105 in section 3 |

`PROCESS_ARCHITECTURE.md` lists memory limits that sum to more than the 77 GB planning estimate once
PostgreSQL, ClickHouse and the broker are included. The limits are ceilings, not simultaneous demand,
but they show that 77 GB is not a hard cap. VictoriaMetrics is missing from the process table and must
be added before the limits can be audited.

## 6. Hugepage allocation per NUMA node

`MEMORY_BUDGET.md` reserves 12 GB. `NUMA_DESIGN.md` boots with `hugepages=16` (16 GB). The `hwcaps`
example in `HARDWARE_ABSTRACTION.md` shows `size_1g: 8` (8 GB). These three numbers are inconsistent.

| Allocation | Total | Node 0 | Node 1 | Use |
|---|---:|---:|---:|---|
| Baseline | 12 GB | 6 GB | 6 GB | 2 KB buffers, no jumbo, tight |
| Recommended | 16 GB | 8 GB | 8 GB | Jumbo or headroom, matches `hugepages=16` |
| hwcaps example | 8 GB | 4 GB | 4 GB | Not sufficient for 36 workers plus tables |

Per-node 8 GB planning breakdown:

| Item | 2 KB buffers | 9 KB buffers |
|---|---:|---:|
| Packet buffers and mempool overhead | 0.8 GB | 3.2 GB |
| FIB tables (per-node share) | 1-2 GB | 1-2 GB |
| Session and NAT working sets | 0.5-1 GB | 0.5-1 GB |
| QoS nodes and queues | 0.1 GB | 0.1 GB |
| Stats, metadata, plugin state | 0.2 GB | 0.2 GB |
| Remaining headroom | 3.9-5.4 GB | 1.5-3.0 GB |

With 6 GB per node and 9 KB buffers, the same items total about 6.4 GB before fragmentation. Jumbo
therefore requires 8 GB per node. A 12 GB total reservation is not sufficient for jumbo frames.

## 7. Packet buffer sizing

Per-worker defaults from `MEMORY_OWNERSHIP.md`:

```text
buffers_per_worker = rx_ring + tx_ring + in_flight_max + burst_headroom
                   = 4,096 + 4,096 + 8,192 + 2,048
                   = 18,432 buffers
```

| Buffer mode | Per worker | 36 workers | Per NUMA node (18 workers) | With 5-10% overhead |
|---|---:|---:|---:|---:|
| 2,048 B | 36 MiB (37.7 MB) | 1.36 GB | 0.68 GB | 1.45-1.55 GB |
| 9,216 B | 162 MiB (169.9 MB) | 6.11 GB | 3.05 GB | 6.4-6.8 GB |
| 2 KB with 5-segment scatter-gather | 180 MiB effective | 6.8 GB effective | 3.4 GB | 7.1-7.5 GB |

The `MEMORY_BUDGET.md` line "36 workers x 18,432 x 2 KB = ~1.36 GB" is arithmetically correct but
excludes mempool overhead, per-worker caches, ring descriptors, and jumbo. It is a lower bound.

`ADR-0012` says "DPDK mempools per NUMA node, with per-worker caches." `MEMORY_OWNERSHIP.md` says
"Packet buffers: DPDK mempool per NUMA node" in one table and "per-worker pool" in another. The model
above uses one pool per NUMA node with per-worker caches. If the implementation uses one pool per
worker, the buffer count is the same but cross-worker free and cache behaviour changes; that must be
resolved before the memory test.

## 8. Database and log buffer overhead

| Store | Steady (GB) | Peak (GB) | Composition |
|---|---:|---:|---|
| PostgreSQL | 8 | 16 | 4 GB shared buffers, 2 GB WAL, 1 GB connections/work_mem, 1 GB page cache |
| ClickHouse | 12 | 16 | 8 GB working set, 4 GB caches; peak for merges |
| Broker | 8 | 8 | 4 GB page cache, 4 GB process heap |
| VictoriaMetrics | 4 | 4 | 2 GB cache, 2 GB working set |

Log pipeline memory:

| Item | Planning value | Note |
|---|---:|---|
| Per-worker ring, 65,536 records at 300 B | 19.7 MB | 36 workers = 708 MB |
| Per-worker ring at 512 B | 33.6 MB | 36 workers = 1.21 GB |
| Collector buffer, 1,000,000 records at 300 B | 300 MB | Plus indexes and spool metadata |
| Disk spool | 100 GB disk | Not RAM; page cache is reclaimable but counted in OS/DB pressure |

The ring location is not specified. If the rings live in VPP hugepages, add 0.7-1.2 GB to the hugepage
reservation. If they live in `vrouter-log`, the 2 GB steady and 4 GB peak log budget must cover them.
The same byte must not be counted twice.

## 9. OS and kernel reserve

| Item | Planning | Note |
|---|---:|---|
| Base OS, systemd, journald, networking | 2 GB | Minimal Debian install |
| Page tables, slab, driver state | 1 GB | 128 GB RAM, 56 cores, 2 x 100G |
| kdump/crash kernel reserve | 0.5-1 GB | Not currently documented; required if kdump is enabled |
| Filesystem and NVMe/RAID metadata | 0.5 GB | RAID-1, XFS/ext4 |
| **Recommended reserve** | **4-6 GB** | 4 GB is a floor, 6 GB is safer |

A 4 GB reserve on a 64 GB appliance is 6.25% of RAM. A 4 GB reserve on a 128 GB appliance is 3.1%.
The same absolute reserve is less protective on the larger system; 6 GB is the better planning value.

## 10. Fragmentation and failure headroom

| Case | Headroom | Share of steady total | Assessment |
|---|---:|---:|---|
| Runtime only, 47 GB | 10 GB | 21% | Adequate for planning |
| All-in-one, 79 GB | 10 GB | 13% | Thin for CoA bursts, log bursts, checkpoint I/O |
| All-in-one, 105 GB peak | 10 GB | 9.5% | Not adequate as a failure margin |

Headroom covers Rust allocator fragmentation, control-plane restart transients, CoA bursts, checkpoint
I/O, log ring backlog, and one-worker loss. DPDK packet buffers are fixed-size and do not fragment like
a heap, but session/NAT/QoS pools can fragment by size class. A 15-20% headroom is a safer planning
target for an all-in-one appliance; 10 GB is only defensible for a runtime-only deployment with
external databases.

## 11. Feasibility verdict

1. **64 GB is a runtime-only target, not an appliance size.** The all-in-one stack is at least 79 GB
   steady and about 105 GB at summed peak. A 64 GB appliance cannot host it.
2. **77 GB is a floor, not a ceiling.** It omits VPP non-hugepage memory and does not clearly assign the
   log rings. A planning range of 80-83 GB steady is more realistic.
3. **96 GB is not a guaranteed appliance ceiling.** It is below the summed peak of 105 GB. It may work
   if peaks are serialized and measured, but that is not proven.
4. **128 GB installed is the credible all-in-one baseline.** It leaves about 23 GB above the summed
   peak, before real measurements.
5. **Jumbo frames change the answer.** 9 KB buffers need 6.4-6.8 GB of packet buffers and 8 GB of
   hugepages per NUMA node. A 64 GB runtime or 12 GB hugepage reservation is not sufficient.
6. **No minimum is supported.** The sizing study in `HARDWARE_ABSTRACTION.md` section 8.1 is still
   required. This document does not close Q-14.

## 12. Required measurements

| Measurement | Why | Gate |
|---|---|---|
| Per-process RSS at 100K sessions, steady and peak | Replace budgets with observed values | G1 |
| Hugepage usage and free pages per NUMA node | Validate 12 vs 16 GB and jumbo | G0/G1 |
| Packet buffer high-water mark per worker | Validate 18,432 default | G1 |
| Log ring occupancy and drop rate at 50K events/s | Validate 0.7-1.2 GB ring cost | G1/G4 |
| PostgreSQL and ClickHouse peak under ingest | Validate 8/16 and 12/16 GB | G1/G6 |
| 72-hour soak with 1% churn | Detect leaks and fragmentation | G1 |
| VPP restart and power-loss recovery | Validate RPO/RTO and memory reclamation | G1/G8 |

## 13. Related documents

- `MEMORY_BUDGET.md`, `CPU_BUDGET.md`, `PERFORMANCE_REQUIREMENTS.md`
- `../01-architecture/PROCESS_ARCHITECTURE.md`, `../01-architecture/HARDWARE_ABSTRACTION.md`
- `../04-dataplane/NUMA_DESIGN.md`, `../04-dataplane/MEMORY_OWNERSHIP.md`
- `../10-decisions/ADR-0012.md`, `ADR-0013.md`, `ADR-0015.md`, `ADR-0021.md`
- `CROSS_DOCUMENT_FEASIBILITY_AUDIT.md`, `FAILURE_RECOVERY_MATRIX.md`
