# HQoS (Hierarchical QoS)

> Document ID: VROUTER-SS-QOS-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Purpose

HQoS enforces bandwidth and scheduling policy at multiple levels so that a subscriber cannot exceed its
aggregate rate while individual services within the subscriber receive differentiated treatment.

## 2. Hierarchy

```mermaid
flowchart TB
  PORT[Egress port shaper] --> SUB1[Subscriber 1 shaper]
  PORT --> SUB2[Subscriber 2 shaper]
  SUB1 --> S1V[Voice queue - strict priority]
  SUB1 --> S1B[Business queue - WFQ 40%]
  SUB1 --> S1D[Default queue - WFQ 40%]
  SUB1 --> S1S[Scavenger queue - WFQ 20%]
  SUB2 --> S2V[Voice queue]
  SUB2 --> S2D[Default queue]
```

Levels:

| Level | Node | Parameters | Count at 100K |
|---|---|---|---|
| 1 | Port | aggregate shaper, scheduler | 2-8 |
| 2 | Subscriber | CIR/PIR, CBS/PBS, priority | 100,000 |
| 3 | Service class | weight, priority, queue limit, WRED | 400,000 (4 classes) |

## 3. Scheduler design

- Strict priority is allowed only at the service-class level and only for one class per subscriber.
- Weighted scheduling uses DRR for variable-size packets, with WFQ weights derived from configured
  bandwidth percentages.
- Each node has a token bucket for shaping and a deficit counter for DRR.
- The port scheduler selects among subscriber nodes; the subscriber scheduler selects among class
  queues.
- No packet is enqueued at more than one level; a queue belongs to exactly one class and subscriber.

## 4. Token bucket parameters

| Parameter | Meaning | Range |
|---|---|---|
| CIR | Committed information rate | 64 kbps - 100 Gbps |
| PIR | Peak information rate | >= CIR, <= port rate |
| CBS | Committed burst size | 1 KB - 1 MB |
| PBS | Peak burst size | >= CBS, <= 4 MB |

Rates are stored in bytes per second with 64-bit precision. Burst sizes are converted to tokens using
the configured rate and a minimum of one MTU.

## 5. Scale and implementation

The DPDK `rte_sched` hierarchy has finite subport/pipe/queue limits. At 100K subscribers and 4 classes,
the required node count exceeds a simple rte_sched mapping. The design therefore uses a **custom
`bng-hqos` VPP plugin** with:

- a per-worker array of subscriber nodes, indexed by a 32-bit handle;
- per-subscriber class queues allocated from a per-worker pool;
- a timing-wheel-free token bucket update on dequeue;
- a two-level DRR scheduler with an active list per level;
- cache-line-aligned node state to avoid false sharing.

If a future VPP release provides a hierarchy that meets the scale, the plugin may delegate to it behind
the same control-plane API.

## 6. Atomic policy update

```mermaid
sequenceDiagram
  participant POL as policy manager
  participant DP as bng-hqos
  participant Q as queues
  POL->>DP: Stage new hierarchy (shadow)
  DP->>DP: allocate nodes/queues, validate rates
  DP-->>POL: staged handle
  POL->>DP: Commit swap
  DP->>Q: switch active hierarchy pointer
  DP->>DP: drain old queues, free after grace period
  DP-->>POL: applied
```

- The active hierarchy pointer is swapped atomically per subscriber.
- In-flight packets in the old hierarchy are drained before free; no packet is lost due to the swap.
- If allocation fails, the old hierarchy remains and the CoA is NAKed.

## 7. Memory

| Structure | Size | 100K x 4 classes |
|---|---:|---:|
| Subscriber node | 128 B | 12.8 MB |
| Class queue | 192 B | 76.8 MB |
| Queue buffers (worst case) | variable | bounded by pool |
| Handles/indexes | 64 B | 25.6 MB |
| **Fixed overhead** | | **~115 MB** |

Packet buffers dominate memory and are budgeted in `../05-performance/MEMORY_BUDGET.md`.

## 8. Congestion management

- Tail drop by default; WRED optional per class.
- Queue limits in bytes, derived from a latency target (default 10 ms at the configured rate).
- ECN marking is out of scope for v1.
- Priority class has a small queue limit to bound jitter.
- Per-queue drop counters and backlog gauges.

## 9. Failure handling

| Failure | Behavior |
|---|---|
| Queue allocation failure | Session install/CoA fails; old policy remains |
| Rate exceeds port capacity | Commit rejected |
| Scheduler node leak | Detected by pool audit; alarm; affected subscriber reset |
| Worker restart | Hierarchy rebuilt for that worker's subscribers |
| Dataplane restart | All hierarchies rebuilt from session state |
| Counter overflow | 64-bit counters; wrap alarm |

## 10. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `QosService.CreateHierarchy` | gRPC | Subscriber profile |
| `QosService.AttachHierarchy` | gRPC | Session/interface |
| `QosService.GetHierarchyStats` | gRPC | Per level |
| `qos.hierarchy.applied` | Event | Generation |
| `DataplaneService.InstallQosHierarchy` | gRPC | DPI |

## 11. Test requirements

- Parent shaper constrains aggregate child traffic.
- Strict priority latency under congestion.
- Weighted bandwidth ratios within 5%.
- 100K hierarchies with 4 classes each.
- Atomic CoA swap with zero loss.
- Memory and handle leak soak.

## 12. Related documents

- `QOS.md`
- `../04-dataplane/QUEUE_DESIGN.md`
- `../05-performance/MEMORY_BUDGET.md`
- `../10-decisions/ADR-0011.md`

---

## 13. Bidirectional subscriber policy

The hierarchy is subscriber-directional. UP receives per-subscriber ingress classification and policing;
DOWN receives per-subscriber egress shaping and hierarchical scheduling. Ingress policing is not
equivalent to shaping: a policer drops/remarks excess traffic, while a shaper queues and delays it.
Do not claim ingress HQoS queueing unless the selected implementation supports and benchmarks it.

Filter-Id maps to a bundle with independent UP and DOWN policy references. For 100K subscribers and
four classes, budget 100K UP bindings, 100K DOWN bindings and up to 400K DOWN class queues, plus any
separately approved ingress queues. Share immutable profile/class metadata where possible; keep
mutable token buckets, queues and counters direction-local. Apply CoA as one atomic generation across
both directions. See `QOS.md` and `RADIUS_FILTER_ID_POLICY_MODEL.md`.


Policy conflict resolution, direction-specific precedence and the ASN-class fallback model are described in `POLICY_PRECEDENCE.md` (proposed; Q-39 open).
