# CGNAT Subsystem

> Document ID: VROUTER-SS-NAT-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Purpose

CGNAT provides subscriber-aware IPv4 address sharing at ISP scale, with deterministic or block-based
port allocation so that every outside address/port can be mapped back to a subscriber and time window.

CGNAT is a policy layer over the NAT44 dataplane. It owns pool hierarchy, subscriber assignment,
allocation mode, logging policy, and exhaustion behavior.

## 2. Architecture

```mermaid
flowchart TB
  SUB[Subscriber session] --> POL[CGNAT policy]
  POL --> MODE{mode}
  MODE -->|PBA| PBA[bng-pba block allocator]
  MODE -->|DET44| DET[det44 deterministic mapping]
  MODE -->|NAPT| NAPT[nat44-ed dynamic ports]
  PBA --> XLT[Translation]
  DET --> XLT
  NAPT --> XLT
  XLT --> LOG[Async allocation log]
  LOG --> RP[Broker]
```

## 3. Pool hierarchy

| Level | Object | Example |
|---|---|---|
| 1 | CGNAT instance | `cgnat-default`, bound to a VRF |
| 2 | Outside pool | `100.64.0.0/10` or public /24 |
| 3 | Port range | 1024-65535, reserved ranges excluded |
| 4 | Subscriber group | ARPU/wholesale group with block size |
| 5 | Subscriber binding | session to block/range |

Pools may overlap with subscriber address pools only if explicitly permitted and non-overlapping in
practice; the commit validator rejects overlap by default.

## 4. Allocation modes

| Mode | Determinism | Logging volume | Best for |
|---|---|---|---|
| PBA | Block per subscriber, ports dynamic within block | Low (per block) | General ISP CGNAT |
| DET44 | Fully deterministic per tuple | Very low | Regulatory regimes requiring lookup without logs |
| NAPT | Dynamic per flow | High if full logging | Small deployments or labs |

Mode is selected per CGNAT instance. A subscriber group may override block size but not the mode in v1.

## 5. Subscriber binding

On session activation:

1. Resolve CGNAT policy from RADIUS/config.
2. Allocate a block (PBA) or compute a deterministic range (DET44).
3. Store binding: subscriber_id, inside IP, outside IP, port range, block ID, start/end time.
4. Install dataplane mapping and logging hook.
5. Emit `nat.block.allocated` with the compliance fields.

On session termination, release the block/range, emit `nat.block.released`, and close the time window.

## 6. Capacity and scale

| Metric | Target |
|---|---:|
| Concurrent subscribers | 100,000 |
| Outside addresses per instance | 65,536 |
| Ports per outside address | 64,512 |
| Blocks per outside address | 64 (block 1024) |
| Concurrent NAT sessions | 4,000,000 |
| New mappings per second | 200,000 |
| Log events per second | 50,000 (PBA), 5,000 (DET44) |

Memory and CPU budgets are in `../05-performance/MEMORY_BUDGET.md` and `CPU_BUDGET.md`.

## 7. Port exhaustion

Triggers:

- no free block for a new subscriber;
- no free port within an existing block;
- outside address pool exhausted.

Behavior (configurable):

| Policy | Action |
|---|---|
| `reject_new` (default) | Reject new subscriber/session; keep existing |
| `reclaim_idle` | Reclaim blocks idle beyond threshold, then retry |
| `overload` | Permit oversubscription with warning (not recommended) |

Every exhaustion event raises an alarm with pool, outside IP, and affected subscriber count.

## 8. Logging and compliance

- PBA: log block allocation and release, not per flow. This is the primary logging reduction.
- DET44: log the subscriber-to-range binding; mapping is recomputable.
- NAPT: log flow creation/deletion, optionally sampled with a documented sampling rate.
- All records include the fields required by `../07-compliance/CGNAT_LOGGING.md`.
- Logging is asynchronous and loss-accounted; forwarding never blocks.

## 9. Hairpinning and special traffic

- Hairpin (inside to inside) is supported within the same CGNAT instance.
- ICMP error translation uses the embedded packet to find the session.
- Fragmented traffic uses a bounded fragment table; overlapping fragments are dropped.
- Protocol-in-protocol (GRE, ESP) is translated only if configured; otherwise dropped with a counter.

## 10. High availability posture

v1 is single-node. CGNAT bindings are checkpointed periodically and on graceful shutdown. On dataplane
restart, bindings are restored from the checkpoint; on control-plane restart, static policy is
reconciled and dynamic bindings are restored from checkpoint. There is no inter-node state sync (A-01).

## 11. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `NatService.CreateCgnatInstance` | gRPC | Config commit |
| `NatService.GetCgnatBindings` | gRPC | By subscriber, inside/outside IP |
| `NatService.GetCgnatUtilization` | gRPC | Pool/port/block usage |
| `nat.block.allocated/released` | Event | Compliance |
| `nat.exhausted` | Event | Alarm |
| `DataplaneService.InstallCgnatBinding` | gRPC | DPI |

## 12. Failure handling

| Failure | Behavior |
|---|---|
| Pool exhausted | Reject new bindings, alarm, existing continue |
| Block allocator corruption | Rebuild from checkpoint; if unavailable, fail closed for new bindings |
| Log pipeline down | Ring buffer, drop-oldest, loss counter, alarm |
| Checkpoint write failure | Retry, alarm; continue forwarding |
| Dataplane restart | Restore bindings, verify no duplicate outside port |
| Control-plane restart | Reload policy, reconcile static, restore dynamic from checkpoint |

## 13. Related documents

- `NAT44.md`, `PBA.md`, `DET44.md`, `NET44.md`
- `../07-compliance/CGNAT_LOGGING.md`
- `../10-decisions/ADR-0009.md`, `ADR-0010.md`
