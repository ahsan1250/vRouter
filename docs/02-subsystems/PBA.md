# PBA (Port Block Allocation)

> Document ID: VROUTER-SS-NAT-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Purpose

PBA assigns each subscriber a contiguous block of outside ports on a shared outside IP. Flows use ports
within the block. Because the block is stable for the session, the operator can log block allocation
instead of every flow, reducing log volume by orders of magnitude while preserving traceability.

## 2. Block model

| Parameter | Values | Default |
|---|---|---|
| Block size | 512, 1024, 2048, 4096 | 1024 |
| Port range | 1024-65535 | 1024-65535 |
| Blocks per outside IP | floor(range / block size) | 62 for 1024 |
| Blocks per subscriber | 1 (v1) | 1 |
| Block hold time after release | 0-3600 s | 300 s |
| Allocation policy | first-fit, round-robin, random | first-fit with randomization |

A block is identified by `(outside_ip, block_index, block_size)`. The port range is
`[base + block_index*size, base + (block_index+1)*size - 1]`.

## 3. Data structures

```text
Pool
  outside_ip[]
    block_bitmap[]        // 1 bit per block: free/used
    subscriber_map[]      // block_index -> subscriber_id
    free_list             // blocks available
Binding
  subscriber_id
  inside_ip
  outside_ip
  block_index
  block_size
  port_bitmap[]           // 1 bit per port in block
  allocated_at
  released_at
```

- `block_bitmap` is 64 bits for 64 blocks; a 64-bit word operation allocates/frees a block atomically
  per outside IP shard.
- `port_bitmap` is 1024 bits (128 bytes) per block; allocated ports are tracked per worker to avoid
  cross-worker contention.
- A block is owned by one worker for the life of the subscriber; the subscriber's traffic is pinned to
  that worker by RSS where possible, or the block is accessed via a per-block lock only on allocation.

## 4. Allocation algorithm

```mermaid
flowchart TD
  A[New subscriber] --> B{Existing binding?}
  B -->|yes| C[Return block]
  B -->|no| D[Select outside IP by hash]
  D --> E{Free block in bitmap?}
  E -->|yes| F[Set bit, bind subscriber, init port bitmap]
  E -->|no| G{Next outside IP}
  G --> D
  G -->|exhausted| H[Reclaim idle blocks]
  H -->|success| F
  H -->|fail| I[Reject + alarm]
  F --> J[Log block allocation]
```

Port allocation within a block: lowest free port, randomized start offset per subscriber to reduce
predictability. Port release is immediate on session close; the block is held for the hold time before
reuse to preserve log correlation.

## 5. Concurrency

- Pool sharded by outside IP; each shard has a single writer for block allocation.
- Port allocation within a block uses per-block atomic bit operations; no global lock.
- Control-plane reads use a snapshot; dataplane writes are per-worker.
- Block allocation and release are serialized per outside IP, not per subscriber.

## 6. Logging

Events:

| Event | Fields | When |
|---|---|---|
| `nat.block.allocated` | subscriber, inside IP, outside IP, block index, port range, timestamp | Session activation |
| `nat.block.released` | same + release reason, duration | Session termination |
| `nat.block.reclaimed` | block, previous subscriber, idle duration | Idle reclaim |
| `nat.port.exhausted` | subscriber, block, outside IP | Block full |

Per-flow logging is optional and disabled by default in PBA mode. The block record plus the subscriber
session record is sufficient to resolve an outside IP/port to a subscriber for the block's time window.

## 7. Memory

| Structure | Size | 100K subscribers |
|---|---:|---:|
| Binding | ~64 B | 6.4 MB |
| Port bitmap | 128 B (1024 ports) | 12.8 MB |
| Block bitmap per outside IP | 8 B | < 1 MB |
| Index entries | ~48 B | 4.8 MB |
| **Total** | | **~25 MB** |

Plus per-flow NAT session entries, budgeted separately.

## 8. Failure handling

| Failure | Behavior |
|---|---|
| No free block | Reclaim idle, then reject; alarm |
| Block bitmap corruption | Rebuild from bindings; fail closed if inconsistent |
| Duplicate block assignment | Detected by bitmap, allocation retried; alarm |
| Worker restart | Blocks on worker restored from checkpoint; ports re-established |
| Checkpoint missing | New bindings blocked until operator intervention; existing flows continue |
| Log pipeline down | Block events spooled; drop-oldest with counter; alarm |

## 9. Security and abuse control

- Per-subscriber port quota (one block in v1) prevents a single subscriber from exhausting the pool.
- Port randomization reduces scanning/prediction.
- Block reuse hold time reduces correlation errors.
- Exhaustion alarms are rate-limited.
- Static block reservations are audited.

## 10. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `NatService.GetPbaBindings` | gRPC | By subscriber/outside IP |
| `NatService.ReclaimBlock` | gRPC | Admin, audited |
| `NatService.GetBlockUtilization` | gRPC | Per pool/outside IP |
| `nat.block.allocated/released` | Event | Compliance |
| `DataplaneService.InstallPbaBlock` | gRPC | DPI |

## 11. Related documents

- `NAT44.md`, `CGNAT.md`, `DET44.md`
- `../07-compliance/CGNAT_LOGGING.md`
- `../10-decisions/ADR-0010.md`
