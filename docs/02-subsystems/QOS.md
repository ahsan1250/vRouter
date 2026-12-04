# QoS Subsystem

> Document ID: VROUTER-SS-QOS-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Scope

Classification, marking, policing, shaping, queueing, and scheduling for subscriber and network
interfaces. Hierarchical QoS is specified in `HQOS.md`.

## 2. Policy object model

```text
class-map CM-VOICE
  match dscp ef
  match access-group ACL-VOICE

policy-map PM-SUB-100M
  class CM-VOICE
    priority level 1
    police cir 10m
  class CM-BULK
    bandwidth remaining 70%
    queue-limit 1024
  class class-default
    shape average 100m
    bandwidth remaining 30%

service-policy PM-SUB-100M
  attach subscriber-profile SP-RESIDENTIAL
```

| Object | Purpose | Referenced by |
|---|---|---|
| class-map | Match conditions | policy-map |
| policy-map | Actions per class | subscriber profile, interface |
| table-map | DSCP/PCP mapping | interface, policy-map |
| policer | srTCM/trTCM | policy-map class |
| shaper | token bucket | policy-map class/interface |
| queue | Buffer and scheduler parameters | policy-map class |
| subscriber-profile | Bundle of QoS/ACL/NAT policies | RADIUS Filter-Id or config |

## 3. Classification

Order:

1. Interface/subscriber policy binding (handle resolved at session install).
2. ACL match (explicit class).
3. DSCP match.
4. PCP match (if VLAN tagged).
5. Default class.

Marking:

- DSCP re-mark on ingress or egress per policy;
- PCP re-mark for 802.1Q/QinQ;
- no marking of control-plane protocol traffic unless explicitly configured.

Classification results are stored in packet metadata; no per-packet policy lookup beyond the handle.

## 4. Policing

| Algorithm | Parameters | Behavior |
|---|---|---|
| srTCM (RFC 2697) | CIR, CBS, EBS | Green/yellow/red; red drop or remark |
| trTCM (RFC 2698) | CIR, PIR, CBS, PBS | Green/yellow/red; red drop or remark |
| Color-aware | Pre-colored by DSCP/PCP | Uses existing color |

Token bucket is per class per subscriber; tokens refilled at packet processing time using the elapsed
time from a per-worker monotonic clock. No timer per policer.

## 5. Shaping and scheduling

- Egress shaper per subscriber (and per class in HQoS).
- Token bucket with CIR/PIR, CBS/PBS; excess is queued up to the queue limit, then dropped.
- Scheduler: strict priority for latency-sensitive classes, DRR/WFQ for remaining bandwidth.
- Queue limits are bytes, not packets, to bound latency.
- WRED is optional per queue; default is tail drop.

## 6. Attachment points

| Point | Direction | Policy |
|---|---|---|
| Access interface | Ingress | Subscriber policing, ACL |
| Access interface | Egress | Per-subscriber shaping/scheduling |
| Uplink interface | Ingress | Network policing, ACL |
| Uplink interface | Egress | Aggregate shaping |
| Subscriber session | Both | Per-subscriber policy from RADIUS |

## 7. Statistics

Per policy/class/queue:

- packets/bytes conforming, exceeding, dropped;
- queue depth (current/max), tail drops, WRED drops;
- shaping rate actual vs configured;
- scheduler dequeues and backlog.

Counters are per-worker and aggregated every 100 ms. No atomic increment per packet; use per-worker
counters and a reader.

## 8. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `QosService.CreatePolicy` | gRPC | Config commit |
| `QosService.GetPolicy` | gRPC | Objects and references |
| `QosService.GetStats` | gRPC | Per policy/queue |
| `qos.policy.applied` | Event | Subscriber/interface |
| `qos.policy.dropped` | Event | Drops above threshold |

## 9. Failure handling

| Failure | Behavior |
|---|---|
| Policy reference missing | Commit rejected |
| Queue allocation failure | Session install fails; no partial policy |
| Shaper misconfiguration | Commit rejected if rate exceeds interface capacity |
| Dataplane restart | Policies reinstalled from config/session state |
| Counter read failure | Last value retained; staleness alarm |
| Policy update failure | Old policy remains; CoA NAK |

## 10. Performance requirements

- Per-subscriber QoS at 100K sessions.
- No per-packet allocation or locking.
- Classification and policing within the packet budget in `../05-performance/CPU_BUDGET.md`.
- Shaping accuracy within 5% at 1 Gbps and above; within 10% at 100 Mbps and below.

## 11. Related documents

- `HQOS.md`, `ACL_SECURITY.md`
- `../04-dataplane/QUEUE_DESIGN.md`
- `../10-decisions/ADR-0011.md`

---

## 12. Subscriber direction and Filter-Id binding

Direction is always defined from the subscriber's perspective:
- **UP / subscriber ingress / upload:** subscriber -> BNG -> provider. Required per-subscriber
  classification and ingress policing/remarking. Ingress queueing/shaping is optional until validated.
- **DOWN / subscriber egress / download:** provider -> BNG -> subscriber. Required per-subscriber
  egress shaping and HQoS scheduling, with optional policing/remarking.

Every subscriber profile resolves to explicit `up_policy_ref` and `down_policy_ref`; neither direction
silently inherits the other. RADIUS Filter-Id (Attribute 11) is a named profile selector, not a rate
string. Example: `FIBER-100M` -> bundle `FIBER-100M` containing `FIBER-100M-UP` and
`FIBER-100M-DOWN`. Rates, CIR/PIR, CBS/PBS, class weights and queue limits are explicit fields and
may differ by direction.

The initial contract requires one unambiguous authoritative Filter-Id per session. Resolve it to
immutable versioned policy handles at session activation; never do a string/database/RADIUS lookup per
packet. CoA stages both directions and swaps one generation atomically. If either side fails, retain
the complete old bundle and NAK; partial directional updates are prohibited. See
`RADIUS_FILTER_ID_POLICY_MODEL.md` and `POLICY_PRECEDENCE.md`.


Policy conflict resolution and the proposed class-selection order are documented in `POLICY_PRECEDENCE.md`; owner approval remains pending (Q-39).
