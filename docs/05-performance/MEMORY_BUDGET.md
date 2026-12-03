# Memory Budget

> Document ID: VROUTER-PF-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Budget at 100K sessions, 2M IPv4 routes, 1M IPv6 routes, 4M NAT sessions

| Component | Budget | Notes |
|---|---:|---|
| OS and page cache | 4 GB | Excludes database page cache |
| VPP hugepages | 12 GB | Buffers, FIB, session/NAT tables, QoS nodes |
| Routing service | 4 GB | RIB, BGP paths, adjacencies, protocol state |
| Subscriber service | 6 GB | 100K sessions, RADIUS, pools, checkpoints |
| Policy service | 4 GB | NAT bindings, QoS objects, ACL |
| Config service | 1 GB | Candidate/running/startup, history |
| Telemetry service | 1 GB | Counter cache, alarms, SNMP |
| Log service | 2 GB | Spool metadata, buffers, indexes |
| API gateway | 1 GB | TLS, sessions, request buffers |
| Headroom | 10 GB | Fragmentation, bursts, failover |
| **vRouter runtime total** | **45 GB** | Meets NFR-212 (<= 64 GB) |
| PostgreSQL | 8 GB | Config, accounting metadata, leases |
| ClickHouse | 12 GB | Compliance and flow analytics |
| Broker (optional Redpanda/Kafka candidate) | 8 GB | Durable log buffer |
| VictoriaMetrics | 4 GB | Time-series |
| **Appliance total** | **77 GB** | Planning estimate only; no supported minimum until the sizing study |

## 2. Per-session memory

| Structure | Bytes | 100K |
|---|---:|---:|
| Control-plane session record | 1,536 | 154 MB |
| RADIUS transaction state | 512 | 51 MB |
| Dataplane session entry | 256 | 26 MB |
| QoS hierarchy state | 512 | 51 MB |
| Timers and indexes | 256 | 26 MB |
| Accounting/checkpoint buffers | 128 | 13 MB |
| **Total** | **3,200** | **320 MB** |

With 2x allocator/shard overhead: ~640 MB. The 6 GB subscriber budget includes 9x headroom for
churn, fragmentation, and CoA bursts.

## 3. Routing memory

| Object | Size | Count | Total |
|---|---:|---:|---:|
| IPv4 RIB entry | 128 B | 2,000,000 | 256 MB |
| IPv6 RIB entry | 192 B | 1,000,000 | 192 MB |
| BGP path | 200 B | 2,000,000 | 400 MB |
| Adjacency | 64 B | 1,000,000 | 64 MB |
| ECMP group | 256 B | 64,000 | 16 MB |
| Policy objects | variable | 10,000 | 20 MB |
| **Total** | | | **~948 MB** |

The 4 GB routing budget covers 4x headroom for update transients and protocol databases.

## 4. NAT memory

| Object | Size | Count | Total |
|---|---:|---:|---:|
| NAT session entry | 192 B | 4,000,000 | 768 MB |
| Subscriber binding | 64 B | 100,000 | 6.4 MB |
| Port bitmap (1024 ports) | 128 B | 100,000 | 12.8 MB |
| Block bitmap | 8 B | 65,536 | 0.5 MB |
| Fragment table | 64 B | 65,536 | 4 MB |
| **Total** | | | **~792 MB** |

The 4 GB policy budget covers NAT, QoS, ACL, and 4x headroom.

## 5. QoS memory

| Object | Size | Count | Total |
|---|---:|---:|---:|
| Subscriber node | 128 B | 100,000 | 12.8 MB |
| Class queue | 192 B | 400,000 | 76.8 MB |
| Handles/index | 64 B | 400,000 | 25.6 MB |
| **Total** | | | **~115 MB** |

Packet buffers for queueing are part of the VPP hugepage budget, not this table.

## 6. VPP hugepages

| Item | Size |
|---|---:|
| Packet buffers (36 workers x 18,432 x 2 KB) | ~1.36 GB |
| FIB tables | ~2 GB |
| Session tables (per-worker working sets) | ~0.5 GB |
| NAT tables | ~1 GB |
| QoS nodes and queues | ~0.2 GB |
| Stats and metadata | ~0.5 GB |
| Headroom / fragmentation | ~6.4 GB |
| **Reserved** | **12 GB** |

Jumbo-frame ports require larger buffers or scatter-gather; add 2 GB if 9000-byte frames are enabled on
all ports.

## 7. Database storage

### 7.1 Compliance log sizing

Formula:

```text
bytes_per_day = events_per_second x 86,400 x average_record_bytes
raw_storage   = bytes_per_day x retention_days
disk_storage  = raw_storage / compression_ratio
```

Assumptions for planning only (not a retention recommendation):

| Scenario | Events/s | Record B | Raw/day | 30 days raw | 30 days at 8x |
|---|---:|---:|---:|---:|---:|
| PBA blocks only, 100K sessions/day | 2.3 | 300 | 60 MB | 1.8 GB | 0.23 GB |
| PBA + 1% flow sampling | 46 | 300 | 1.2 GB | 36 GB | 4.5 GB |
| Full NAPT flow logging, 4M sessions/day | 92 | 300 | 2.4 GB | 72 GB | 9 GB |
| Peak 50K events/s | 50,000 | 300 | 1.3 TB | 39 TB | 4.9 TB |

The last row shows why full per-flow logging is not the default. PBA/DET44 binding logs are the
designed mode. Actual retention is a legal input (A-04); this table is capacity planning, not policy.

### 7.2 Other storage

| Store | 30-day estimate | Notes |
|---|---:|---|
| PostgreSQL config/leases | 20 GB | Includes history and audit |
| VictoriaMetrics metrics | 50 GB | 10K series, 15 s resolution |
| ClickHouse audit | 10 GB | Hash-chained audit records |
| Broker retention | 50 GB | 24-72 h buffer |
| Local log spool | 100 GB | Bounded, drop-oldest |

## 8. Memory failure behavior

| Condition | Behavior |
|---|---|
| vRouter runtime > 80% | Warning alarm; reject new sessions if > 90% |
| Hugepage exhaustion | Refuse start or reduce queues; explicit error |
| Subscriber service > limit | Shed new auth, preserve existing sessions |
| Log spool > 80% | Warn; drop oldest with loss counter |
| Database memory pressure | Throttle ingestion; alarm; forwarding unaffected |
| OOM killer risk | systemd memory limits prevent dataplane OOM |

## 9. Measurement plan

- RSS per process at 0, 1K, 10K, 50K, 100K sessions.
- Hugepage in-use and free per NUMA node.
- Per-pool allocation counts and fragmentation.
- 72-hour soak with 1% churn; slope of memory growth must be ~0.
- Database size growth per million events.

## 10. Related documents

- `PERFORMANCE_REQUIREMENTS.md`, `CPU_BUDGET.md`, `BENCHMARK_PLAN.md`
- `../04-dataplane/MEMORY_OWNERSHIP.md`
- `../07-compliance/RETENTION_POLICY.md`
- `../10-decisions/ADR-0012.md`, `ADR-0015.md`
