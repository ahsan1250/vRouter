# IS-IS Subsystem

> Document ID: VROUTER-SS-RT-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

IS-IS (ISO 10589, RFC 1195 for IP, RFC 5308 for IPv6) with Level-1, Level-2, and Level-1-2 routing.
Wide metrics (RFC 5305) are mandatory. Segment routing and MPLS TE are out of scope for v1.

## 2. Adjacency state machine

| State | Meaning | Transition |
|---|---|---|
| Down | No IIH received | IIH received -> Init |
| Init | IIH seen, neighbor not listed | Point-to-point or broadcast adjacency -> Up |
| Up | Adjacency established | Hold timer expiry or error -> Down |

Timers: hello 10 s / hold 30 s on broadcast; point-to-point hello 3 s / hold 9 s (configurable).
Authentication: HMAC-MD5 (RFC 5304) and HMAC-SHA (RFC 5310) per level.

## 3. Levels and areas

- Level-1: intra-area routing within an area.
- Level-2: inter-area/backbone routing.
- Level-1-2 router: attaches L1 to L2, sets ATT bit, and leaks L1 routes into L2 per policy.
- NET (Network Entity Title) is configured per instance; system ID must be unique.
- Each VRF runs an independent IS-IS instance.

## 4. LSDB and SPF

- LSPs (Link State PDUs) with sequence number, checksum, remaining lifetime, and overload bit.
- Per-level LSDB: L1 and L2 LSPs, pseudonode LSPs on broadcast networks.
- SPF is triggered by LSP change with delay/hold; partial SPF for leaf changes.
- ECMP up to 64 next hops.
- Overload bit is set during startup and graceful shutdown; it can be set manually.
- Prefix attributes: up/down bit, external bit, and metric.

## 5. Interfaces and policy

- Per-interface: level, metric, hello/hold, network type, passive, authentication, BFD, MTU.
- Redistribution from connected/static/BGP/OSPF with route map and metric.
- Route leaking between L1 and L2 is explicit and policy-controlled.
- Max LSP count and max SPF rate per instance.

## 6. Convergence targets

| Event | Target |
|---|---|
| Neighbor down (BFD) | <= 150 ms detection |
| SPF for 1,000 nodes | <= 200 ms |
| SPF for 10,000 nodes | <= 1 s |
| Full adjacency after boot | <= 30 s |

## 7. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `RoutingService.CreateIsisInstance` | gRPC | Per VRF/AFI |
| `RoutingService.GetIsisNeighbors` | gRPC | Level, state, counters |
| `RoutingService.GetIsisLsdb` | gRPC | Summary and detail |
| `routing.isis.neighbor.up/down` | Event | Level, neighbor, reason |
| `routing.isis.spf.run` | Event | Duration, nodes, reason |

## 8. Failure handling

| Failure | Behavior |
|---|---|
| Hold timer expiry | Adjacency down, SPF, routes withdrawn |
| Authentication failure | IIH dropped, log rate-limited, alarm after threshold |
| LSP overflow | Reject new LSPs, alarm, preserve existing |
| Sequence number wrap | Purge and re-originate with new sequence space; alarm |
| SPF storm | Backoff, alarm at sustained rate |
| Control-plane restart | Adjacencies re-established; GR (RFC 5306) optional |

## 9. Security

- Authentication mandatory per level where configured.
- Max LSP/SPF/neighbor limits.
- IIH rate limiting and CoPP classification.
- No IS-IS PDU is forwarded in the dataplane.

## 10. Related documents

- `ROUTING.md`, `OSPF.md`, `VRF.md`
- `../09-testing/INTEGRATION_TEST_STRATEGY.md`
