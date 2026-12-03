# Telemetry

> Document ID: VROUTER-MG-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Sources

| Source | Data | Mechanism |
|---|---|---|
| VPP stats segment | interface, node, error, session, NAT counters | Shared memory poll |
| Dataplane plugins | per-stage, per-subscriber, per-policy counters | Per-worker arrays |
| Rust services | request rate, latency, queue depth, state counts | Prometheus client |
| Session/NAT managers | active counts, allocation rates | Snapshots |
| Audit/log pipeline | ingest rate, lag, loss | Internal metrics |
| Host | CPU, memory, disk, NIC, thermal | node_exporter-style collector |

## 2. Data model

| Type | Use | Example |
|---|---|---|
| Counter | Monotonic totals | `vrouter_dp_rx_packets_total` |
| Gauge | Current value | `vrouter_sessions_active` |
| Histogram | Latency/size distribution | `vrouter_api_request_duration_seconds` |
| Event | Discrete occurrence | `subscriber.session.activated` |
| Log | Structured record | JSON with trace ID |

Naming: `vrouter_<subsystem>_<object>_<unit>`. Labels are bounded; no subscriber ID or IP as a label.

## 3. Collection and aggregation

```mermaid
flowchart LR
  W0[worker 0 counters] --> AGG[aggregator]
  W1[worker 1 counters] --> AGG
  WN[worker N counters] --> AGG
  AGG --> CACHE[snapshot cache]
  CACHE --> PROM[Prometheus exporter]
  CACHE --> GRPC[gRPC stream]
  CACHE --> SNMP[SNMP cache]
  CACHE --> VM[VictoriaMetrics]
```

- Per-worker counters are read without atomics; the aggregator sums them.
- Aggregation interval: 1 s for internal, 10 s for export by default.
- Counters are 64-bit and wrap-safe.
- No per-packet telemetry. High-frequency events are sampled or aggregated.

## 4. Export interfaces

| Interface | Consumer | Format | Interval |
|---|---|---|---|
| Prometheus `/metrics` | Prometheus/VictoriaMetrics | text exposition | 10 s |
| gRPC `TelemetryService.Stream` | OSS/BSS, collectors | protobuf | 1-60 s |
| WebSocket `/telemetry/stream` | Web UI | JSON | 1-5 s |
| IPFIX | Flow collector | IPFIX | 10 s |
| SNMP | NMS | MIB | poll |
| Syslog | SIEM | RFC 5424 | event |

## 5. Cardinality control

- No subscriber IP, MAC, or username as a metric label.
- Per-subscriber data is available through on-demand APIs, not metrics.
- Interface labels are bounded by port count.
- Policy labels are bounded by configured policy count.
- If a label set exceeds 10,000 series, aggregate and alarm.

## 6. Sampling

| Data | Default | Notes |
|---|---|---|
| Packet-level | Disabled | No payload; sampled trace only |
| NAT flow logs | Disabled (PBA/DET44 default) | Block logs instead |
| ACL logs | Sampled 1:1000 | Rate-limited |
| Path trace | On demand | Time-limited |
| Metrics | Full counters | Aggregated |

## 7. Retention

| Store | Default | Notes |
|---|---|---|
| Prometheus/VictoriaMetrics | 90 days | Configurable |
| ClickHouse logs | per retention policy | Legal input |
| Local ring buffers | seconds to minutes | Bounded |
| Audit | per retention policy | Legal input |

## 8. Alarms

| Alarm | Condition | Severity |
|---|---|---|
| CPU high | > 90% for 10 s | Major |
| Memory high | > 90% | Major |
| Session threshold | > 80% / 90% of licensed/designed | Warning/Critical |
| Pool exhausted | Address/NAT pool full | Critical |
| BGP peer down | Session down > 30 s | Major |
| Log loss | > 0.01% over 5 min | Major |
| Integrity failure | Chain verification fails | Critical |
| Disk full | > 90% | Critical |
| Clock skew | > 1 s | Warning |

Alarms are deduplicated, rate-limited, and correlated with a root-cause ID where possible.

## 9. Backpressure

- Telemetry readers never block dataplane workers.
- If the exporter is slow, the snapshot cache drops old samples and counts drops.
- gRPC streams have bounded buffers; slow consumers are disconnected.
- Prometheus scrape timeout does not affect collection.
- Log pipeline backpressure is separate (see `../07-compliance/CGNAT_LOGGING.md`).

## 10. High-frequency dataplane counters

- Per-worker counters are plain integers updated by the owning worker.
- The aggregator reads them with a seqlock or double-buffer to avoid torn reads.
- No atomic increment per packet.
- Counter reset is coordinated with the aggregator to avoid negative deltas.
- 64-bit counters are exported as Prometheus counters with `_total` suffix.

## 11. Related documents

- `SNMP_ARCHITECTURE.md`, `WEB_GUI_ARCHITECTURE.md`
- `../05-performance/BENCHMARK_PLAN.md`
- `../10-decisions/ADR-0018.md`
