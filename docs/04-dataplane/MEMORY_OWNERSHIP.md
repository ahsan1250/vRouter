# Memory Ownership

> Document ID: VROUTER-DP-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Principles

1. Every buffer has exactly one owner at any time.
2. Ownership transfer is explicit and happens only at defined boundaries.
3. The fast path performs no allocation and no free.
4. All shared structures are either read-only after publication or owned by one worker.
5. Every pool has a bounded size and a leak detector.

## 2. Memory classes

| Class | Allocator | Owner | Lifetime | Example |
|---|---|---|---|---|
| Packet buffers | DPDK mempool per NUMA node | Worker | RX to TX | 2 KB buffers |
| Session entries | Per-worker pool | Worker | Session | 256 B entries |
| NAT entries | Per-worker pool | Worker | Binding | 192 B entries |
| QoS nodes/queues | Per-worker pool | Worker | Policy lifetime | 128/192 B |
| FIB nodes | Main heap at configuration time | FIB manager | Route lifetime | Mtrie nodes |
| Control-plane objects | Rust allocator | Service | Config/session | Session records |
| Hugepages | Boot reservation | VPP | Process lifetime | 1 GB pages |

## 3. Buffer lifecycle

```mermaid
stateDiagram-v2
  [*] --> Free: mempool init
  Free --> RX: NIC DMA
  RX --> Worker: descriptor
  Worker --> Worker: parse/NAT/QoS
  Worker --> TX: enqueue
  TX --> Free: completion
  Worker --> Free: drop
  TX --> Free: TX error
```

Rules:

- A buffer returned to the pool must have its metadata reset by the owning worker.
- No buffer is enqueued to another worker's ring in the fast path.
- Clones are allowed only for replication (multicast, mirroring) and are counted.
- A buffer held longer than the maximum pipeline latency is a leak; the watchdog logs the pool and
  worker.

## 4. Mempool sizing

Per worker:

```text
buffers_per_worker = rx_ring + tx_ring + in_flight_max + burst_headroom
```

Defaults:

| Parameter | Value |
|---|---:|
| RX ring | 4,096 descriptors |
| TX ring | 4,096 descriptors |
| In-flight max | 8,192 |
| Burst headroom | 2,048 |
| Buffers per worker | ~18,432 |
| Buffer size | 2,048 B |
| Per-worker memory | ~36 MB |
| 32 workers | ~1.15 GB |

Jumbo frames use 9,216-byte buffers or scatter-gather; the choice is per port and recorded in hwcaps.

## 5. Ownership boundaries

| Boundary | Transfer | Rule |
|---|---|---|
| NIC to worker | Buffer ownership | Worker must return or transmit |
| Worker to NIC | Buffer ownership | NIC returns on completion |
| Worker to punt ring | Ownership | Control plane must free after processing |
| Dataplane to log ring | Copy of metadata | No packet buffer ownership transfer |
| Control plane to DPI | Serialized objects | No shared memory pointers |
| DPI to VPP | Binary API | VPP owns resulting objects |

## 6. Shared read-mostly structures

- FIB tables: published by RCU; readers never block.
- Session tables: per-worker, so no sharing in the fast path.
- NAT port bitmaps: per-outside-IP shard; atomic bit operations only.
- QoS hierarchy: active pointer swapped atomically per subscriber.
- Counters: per-worker, no atomics; aggregator reads with a seqlock or double-buffer.

## 7. Leak detection

| Mechanism | Frequency | Action |
|---|---|---|
| Mempool in-use delta | 10 s | Warn if monotonic increase over 5 intervals |
| Session pool audit | 60 s | Reconcile allocated vs table entries |
| NAT pool audit | 60 s | Reconcile bindings vs port bitmaps |
| QoS pool audit | 60 s | Reconcile nodes vs hierarchy count |
| Buffer age histogram | 60 s | Warn if p99.9 age exceeds budget |

## 8. Failure behavior

| Failure | Behavior |
|---|---|
| Mempool empty | Drop packet, increment buffer_drops, alarm |
| Pool corruption | Fail closed for new allocations, alarm, preserve existing |
| Leak detected | Alarm, capture diagnostics, optional worker restart |
| Hugepage exhaustion | `vrouter-dp` refuses to start or scale down queues with explicit error |
| Allocation in fast path (bug) | Assertion in debug builds; production drops and counts |

## 9. Related documents

- `PACKET_PIPELINE.md`, `RX_TX_ARCHITECTURE.md`, `QUEUE_DESIGN.md`
- `../05-performance/MEMORY_BUDGET.md`
- `../10-decisions/ADR-0012.md`
