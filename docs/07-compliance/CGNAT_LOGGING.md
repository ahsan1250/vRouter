# CGNAT Logging

> Document ID: VROUTER-CMP-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Architecture

```mermaid
flowchart LR
  DP[VPP NAT/PBA/DET44] -->|IPFIX / ring| COL[vrouter-log]
  COL -->|validate, normalize| BUF[Bounded buffer]
  BUF -->|produce| RP[Broker abstraction: Redpanda candidate]
  RP -->|consume| CH[ClickHouse]
  CH -->|query| API[Audit API]
  BUF -->|spool| DISK[(Local disk)]
  CH -->|archive| OBJ[(Object storage)]
```

The forwarding path never waits for a database write. Logging is a one-way, asynchronous pipeline with
bounded buffers and explicit loss accounting.

## 2. Event schema

```text
event_id          UUIDv7
event_type        session.login | session.logout | nat.alloc | nat.release |
                  pba.block.alloc | pba.block.release | det44.bind | det44.release |
                  auth.failure | coa.change | config.audit
event_time        timestamptz (UTC)
observed_time     timestamptz (collector)
subscriber_id     string
subscriber_username string
session_id        string
accounting_event_id string
nas_id            string
nas_ip            inet
inside_ip         inet
outside_ip        inet
inside_port       uint16
outside_port      uint16
protocol          uint8
src_ip / src_port inet/uint16
dst_ip / dst_port inet/uint16
port_block_start  uint16
port_block_end    uint16
allocation_id     UUID
cause             string
correlation_id    UUID
schema_version    uint16
integrity_hash    bytes
```

Rules:

- `event_time` is generated at the source with a monotonic sequence and NTP-corrected wall clock.
- `observed_time` is set by the collector; the difference is monitored for clock skew.
- `event_id` is globally unique; consumers deduplicate on it.
- `correlation_id` links session, accounting, and NAT events.

## 3. Event production

| Mode | Events | Volume | Notes |
|---|---|---|---|
| PBA | block alloc/release | 2 per session | Default CGNAT mode |
| DET44 | binding alloc/release | 2 per session | Mapping recomputable |
| NAPT | flow create/delete | 2 per flow | High volume; optional |
| Session | login/logout | 2 per session | Always |
| Auth failure | failure | per attempt | Rate-limited |

PBA/DET44 are the baseline modes because they preserve traceability with low log volume.

### 3.1 Per-flow vs block/binding logging: evaluation required

Per-flow NAPT logging is **not finalized as mandatory or optional**. The decision needs measured
performance, storage, and compliance impact:

| Dimension | Block/binding logging | Per-flow NAPT logging | Evidence needed |
|---|---|---|---|
| Event volume | 2 per session | 2 per flow | Flow arrival rate at 100K subscribers |
| Dataplane cost | Low; allocation event only | Higher; create/delete per flow | pps and CPU at 64 B and IMIX |
| Storage | GB/day range | TB/day range at high flow churn | 30-day projection per 100K subs |
| Query resolution | Subscriber + block + time | Subscriber + exact inside/outside tuple | Lookup latency at 30 days |
| Compliance fit | Sufficient if regulator accepts block/binding | Strongest per-connection traceability | Legal confirmation |
| Failure behavior | Loss counted per block event | Loss counted per flow event; higher loss risk | Pipeline saturation test |

The collector schema must support both modes without a breaking change. The default lab mode is
block/binding; per-flow can be enabled for a bounded capture window or a specific subscriber set.

## 4. Delivery guarantees

| Stage | Guarantee | Failure behavior |
|---|---|---|
| Dataplane to collector | At-most-once per ring slot | Drop-oldest, loss counter |
| Collector to broker | At-least-once | Retry, idempotent producer |
| Broker to ClickHouse | At-least-once | Dedup by event_id |
| ClickHouse to archive | At-least-once | Manifest + checksum |

End-to-end: at-least-once for records that reach the collector; loss is detectable via sequence gaps and
ring drop counters. The system does not claim exactly-once.

## 5. Buffering and backpressure

| Buffer | Size | Overflow policy |
|---|---:|---|
| Per-worker log ring | 65,536 records | Drop oldest, increment loss |
| Collector memory buffer | 1,000,000 records | Spool to disk |
| Disk spool | 100 GB | Drop oldest, alarm |
| Broker retention | 24-72 h | Producer blocks/retries |
| ClickHouse insert batch | 10,000 rows or 1 s | Retry |

Backpressure never propagates to the dataplane. When the pipeline is saturated, the dataplane drops
records and counts them.

## 6. Loss detection

- Per-worker sequence numbers on records.
- Collector tracks gaps and exports `log_loss_total{stage,worker}`.
- Broker producer tracks failed sends.
- ClickHouse consumer tracks duplicates and gaps.
- An alarm fires when loss exceeds 0.01% over 5 minutes.

## 7. Integrity

- Each record has a hash over canonical fields plus the previous record hash (per partition chain).
- Periodic checkpoints store the chain head in PostgreSQL.
- Verification API recomputes the chain for a time range.
- Archive manifests include SHA-256 of each file and the chain head.
- Tampering is detectable, not prevented, at the application layer.

## 8. Query and lookup

| Query | Index | Target |
|---|---|---|
| By subscriber + time | `(subscriber_id, event_time)` | <= 5 s for 30 days |
| By inside IP + time | `(inside_ip, event_time)` | <= 5 s |
| By outside IP/port + time | `(outside_ip, outside_port, event_time)` | <= 5 s |
| By session ID | `(session_id)` | <= 2 s |
| By allocation ID | `(allocation_id)` | <= 2 s |
| Export time range | partition pruning | <= 60 s per 1M rows |

ClickHouse tables are partitioned by day and ordered by the primary lookup key. Retention is enforced by
TTL or partition drop per policy.

## 9. Capacity planning

See `../05-performance/MEMORY_BUDGET.md` section 7. The key design decision: PBA/DET44 logging is per
block/binding, not per flow, reducing volume by orders of magnitude. Full NAPT flow logging is available
but must be sized explicitly.

## 10. Security

- Collector and broker/ClickHouse communication uses TLS.
- ClickHouse access is role-based; only `auditor`/`compliance` can query.
- Records are encrypted at rest.
- Export requires explicit permission and is audited.
- No payload data is logged.

## 11. Related documents

- `PTA_REQUIREMENTS.md`, `AUDIT_ARCHITECTURE.md`, `RETENTION_POLICY.md`
- `../02-subsystems/CGNAT.md`, `PBA.md`, `DET44.md`
- `../10-decisions/ADR-0014.md`
