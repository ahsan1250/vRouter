# Queue Design

> Document ID: VROUTER-DP-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Queue inventory

| Queue | Location | Producer | Consumer | Depth | Drop policy |
|---|---|---|---:|---:|---|
| RX ring | NIC | NIC | Worker | 4,096 | NIC drop, rx_miss |
| TX ring | NIC | Worker | NIC | 4,096 | Worker drop, tx_drop |
| Punt queue | Shared ring | Worker | Control plane | 8,192 | Drop oldest, punt_drop |
| Exception queue | Shared ring | Worker | Control plane | 4,096 | Drop, exception_drop |
| Fragment queue | Per-worker | Worker | Worker | 1,024 | Drop, frag_drop |
| NAT log ring | Per-worker | Worker | Log collector | 65,536 | Drop oldest, log_drop |
| Event ring | Per service | Service | Event manager | 16,384 | Drop, event_drop |
| Accounting spool | Disk | Subscriber | RADIUS | bounded by disk | Spool full alarm |
| HQoS class queue | Per subscriber/class | Scheduler | TX | bytes-based | Tail drop/WRED |

## 2. Punt queue

Punt traffic includes PPPoE discovery, LCP/auth, DHCP, ARP/ND, RA, and control-plane IP packets.

- Classification: CoPP class assigned before enqueue.
- Priority: critical control traffic (BFD/LACP) has a separate high-priority ring.
- Rate limits: per class and per interface.
- Backpressure: when the ring is full, drop the lowest-priority class first.
- Ordering: per-session ordering is preserved for PPPoE control frames by hashing to a sub-ring.

## 3. Exception queue

Exceptions are packets that require control-plane attention but are not protocol traffic:

- TTL expired, ICMP unreachable, MTU exceeded;
- unknown session with `punt` policy;
- fragment reassembly timeout;
- ACL log samples.

Exceptions are rate-limited and aggregated; the control plane generates ICMP at a bounded rate.

## 4. Log ring

- Fixed-size records (metadata only, no payload).
- Per-worker ring to avoid contention; collector drains round-robin.
- Drop-oldest when full; a sequence number detects gaps.
- The collector persists to disk spool before exporting to the broker.
- Loss counters are exported per worker and per event type.

## 5. HQoS queues

- Per subscriber per class; queue limits in bytes.
- Default queue limit derived from `rate x latency_target`, minimum one MTU.
- Strict-priority queue has a smaller limit to bound jitter.
- WRED thresholds are percentages of the queue limit.
- Queue depth and drop counters are per queue and aggregated.

## 6. Backpressure

| Condition | Signal | Action |
|---|---|---|
| TX ring > 80% | Scheduler | Reduce dequeue rate for that port |
| Punt ring > 80% | CoPP | Tighten policers, drop low priority |
| Log ring > 80% | Logger | Increase drain rate, warn |
| Mempool < 10% | Worker | Drop new packets, alarm |
| Accounting spool > 80% | Subscriber | Warn, throttle interim updates |

Backpressure never blocks a worker; it changes drop/schedule decisions.

## 7. Queue-to-core mapping

```mermaid
flowchart LR
  P0[Port 0] --> Q0[RXQ 0] --> W0[Worker 0]
  P0 --> Q1[RXQ 1] --> W1[Worker 1]
  P1[Port 1] --> Q2[RXQ 2] --> W2[Worker 2]
  P1 --> Q3[RXQ 3] --> W3[Worker 3]
  W0 --> T0[TXQ 0] --> P0
  W1 --> T1[TXQ 1] --> P0
  W2 --> T2[TXQ 2] --> P1
  W3 --> T3[TXQ 3] --> P1
```

A worker may transmit on any port's TX queue, but the queue index is chosen to preserve locality. Cross-
port TX is allowed; cross-NUMA TX is avoided by configuration.

## 8. Monitoring

- Per-queue packets, bytes, drops, and depth.
- Punt/exception/log drop reasons.
- HQoS queue backlog and drop rate.
- Backpressure events per port.
- Queue depth histograms for capacity planning.

## 9. Related documents

- `PACKET_PIPELINE.md`, `RX_TX_ARCHITECTURE.md`, `MEMORY_OWNERSHIP.md`
- `../02-subsystems/HQOS.md`
- `../05-performance/CPU_BUDGET.md`
