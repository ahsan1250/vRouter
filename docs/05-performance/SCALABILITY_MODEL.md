# Scalability Model

> Document ID: VROUTER-PF-005 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Purpose

Describe how capacity changes with cores, memory, ports, subscribers, and log rate. The model is used
for sizing and for identifying bottlenecks before benchmarking. It is not a substitute for measurement.

## 2. Throughput model

```text
throughput_pps = workers x pps_per_worker x efficiency
pps_per_worker = min(cpu_limit, memory_limit, pcie_limit)
```

Assumptions (to be validated):

| Factor | Baseline | Notes |
|---|---:|---|
| Workers | 36 | 56-core platform |
| pps per worker at 64 B | 4.1 Mpps | 290 cycles/packet combined path |
| Efficiency | 0.85 | Scheduling, cache, PCIe overhead |
| Aggregate at 64 B | 125 Mpps | Below the 148.8 Mpps line-rate target |
| Aggregate at IMIX | 200 Gbps | Larger packets reduce pps |

The 64 B target is the most demanding. If measured pps per worker is below 4.1 Mpps, the gap must be
closed with vectorization, offload, or more workers; it cannot be assumed.

### 2.1 Scaling curve

| Workers | 64 B aggregate (Mpps) | IMIX aggregate (Gbps) |
|---:|---:|---:|
| 8 | 28 | 44 |
| 16 | 56 | 88 |
| 24 | 84 | 132 |
| 32 | 112 | 176 |
| 36 | 125 | 198 |
| 42 | 146 | 231 |

Beyond 36 workers, PCIe and memory bandwidth become limiting; the curve flattens. The model is
validated by measuring 8/16/24/32/36-worker configurations.

## 3. Session model

```text
memory = base + sessions x per_session
lookup_capacity = workers x lookups_per_second_per_worker
```

| Metric | Value |
|---|---:|
| Per session | 3.2 KB control + 256 B dataplane |
| 100K sessions | ~320 MB working set, 6 GB budget |
| Session install rate | 5,000/s per service shard |
| Shards | 64 |
| Theoretical install rate | 320,000/s (bounded by RADIUS and DB) |
| Practical install rate | 2,000-5,000/s |

The bottleneck at 100K is RADIUS and PostgreSQL, not the in-memory session table.

## 4. NAT model

```text
nat_memory = sessions x 192 B + subscribers x (binding + bitmap)
nat_lookup_capacity = workers x lookups_per_second
```

| Metric | Value |
|---|---:|
| NAT sessions | 4M |
| Memory | ~800 MB |
| New mappings | 200,000/s design, 50,000/s practical |
| PBA block allocations | 2,000/s |
| DET44 resolution | arithmetic, ~1M/s |

PBA allocation is serialized per outside IP; the number of outside IPs determines concurrency. With
65,536 outside IPs and 1,024-port blocks, the allocator can sustain high concurrency.

## 5. Log pipeline model

```text
ingest_rate = events_per_second
redpanda_partitions = ceil(ingest_rate / partition_throughput)
clickhouse_nodes = ceil(ingest_rate / node_throughput)
```

| Component | Per-unit capacity | Notes |
|---|---:|---|
| Log collector | 100K events/s | Batched, async |
| Broker partition | 50K events/s | Replicated |
| ClickHouse node | 200K inserts/s | Batched inserts |
| Query latency | < 5 s for 30-day indexed query | Depends on index |

At 50K events/s, one broker topic with 4 partitions and one ClickHouse node is sufficient. At
500K events/s, add partitions and nodes; the collector scales horizontally.

## 6. Routing model

| Metric | Per unit | 2M routes |
|---|---:|---:|
| RIB memory | 128 B/route | 256 MB |
| FIB memory | 64 B/route | 128 MB |
| BGP path memory | 200 B/path | 400 MB |
| SPF time, 10K nodes | ~1 s | CPU-bound |
| FIB programming | 10K routes/s | Batched |

Routing scale is bounded by memory and SPF CPU, not by the dataplane lookup.

## 7. Port and queue model

```text
queues_per_port = min(nic_max_queues, workers_on_numa_node)
```

At 36 workers over 2 NUMA nodes, each port can have 18 queues. 100G at 64 B needs ~8.3 Mpps per queue,
which is within a single worker's capacity. More queues improve distribution but add per-queue memory.

## 8. Bottleneck ranking

| Rank | Bottleneck | Symptom | Mitigation |
|---:|---|---|---|
| 1 | Per-worker packet processing | pps flat as workers increase | Vectorization, offload, faster CPU |
| 2 | PCIe bandwidth | throughput cap below line rate | Gen4 platform, more ports per root |
| 3 | Memory bandwidth | cache misses, latency | NUMA locality, smaller working set |
| 4 | RADIUS/DB | slow session ramp | Local cache, batching, more servers |
| 5 | Log pipeline | spool growth, drops | More partitions/nodes, sampling |
| 6 | Control-plane CPU | slow convergence/commits | Sharding, incremental algorithms |

## 9. Capacity planning examples

| Deployment | Sessions | Throughput | NAT | Planning estimate |
|---|---:|---:|---|---|
| Small ISP | 10,000 | 40 Gbps | 1M | 32 cores, 64 GB |
| Regional ISP | 50,000 | 100 Gbps | 2M | 48 cores, 96 GB |
| Target | 100,000 | 200 Gbps | 4M | 56 cores, 128 GB |
| Headroom | 200,000 | 200 Gbps | 8M | 2 x 56 cores or next-gen |

Values are planning estimates; validate with the benchmark plan.

## 10. Validation

- Measure throughput at 8/16/24/32/36 workers; compare to the curve.
- Measure session ramp with 1/2/4 RADIUS servers.
- Measure log ingest at 10K/50K/100K events/s.
- Measure FIB convergence at 10K/100K/1M routes.
- Record deviations and update this model; do not leave stale assumptions.

## 11. Related documents

- `PERFORMANCE_REQUIREMENTS.md`, `CPU_BUDGET.md`, `MEMORY_BUDGET.md`, `BENCHMARK_PLAN.md`
- `../04-dataplane/NUMA_DESIGN.md`
