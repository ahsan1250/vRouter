# OSPF Subsystem

> Document ID: VROUTER-SS-RT-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

OSPFv2 (RFC 2328) for IPv4 and OSPFv3 (RFC 5340) for IPv6. Stub, NSSA, and normal areas; virtual links
are supported only where explicitly configured. OSPF-TE and opaque LSAs are out of scope.

## 2. Adjacency state machine

| State | Meaning | Transition |
|---|---|---|
| Down | No hello received | Hello received -> Init |
| Attempt | NBMA only, sending hello | Hello received -> Init |
| Init | Hello seen, router not listed | Bidirectional hello -> 2-Way |
| 2-Way | Bidirectional communication | DR/BDR election or adjacency needed -> ExStart |
| ExStart | Master/slave negotiation | DBD exchange -> Exchange |
| Exchange | DBD exchange | Last DBD -> Loading |
| Loading | LSR/LSU for missing LSAs | All requested LSAs received -> Full |
| Full | Adjacency complete | Timeout/error -> Down |

Timers: hello 10 s / dead 40 s on broadcast; configurable per interface. Authentication: null, simple,
MD5 (v2), and IPsec AH/ESP (v3).

## 3. LSDB and SPF

- Per area, per AFI: router, network, summary, ASBR-summary, external, NSSA, link LSAs.
- LSDB is versioned with sequence numbers and checksums; self-originated LSAs are tracked.
- SPF runs on LSDB change with a delay (default 50 ms) and hold (default 5 s).
- Incremental SPF is used for leaf changes; full SPF for topology changes.
- ECMP is supported up to 64 next hops.
- Stub areas inject a default route; NSSA translates type-7 to type-5 at the ABR/ASBR per policy.

## 4. Areas and virtualization

| Role | Behavior |
|---|---|
| Internal router | All interfaces in one area |
| ABR | Interfaces in multiple areas; originates summary LSAs |
| ASBR | Redistributes external routes; originates type-5/7 LSAs |
| Virtual link | Carries area 0 traffic over a transit area; requires explicit config |

Each VRF runs an independent OSPF instance with its own router ID, areas, and LSDB.

## 5. Interfaces and policy

- Per-interface: area, cost, priority, hello/dead, network type, passive, authentication, MTU ignore.
- Redistribution from connected/static/BGP/IS-IS with route map and metric type.
- Inbound/outbound filter on LSAs is limited to summary filtering; full policy is applied at
  redistribution.
- Max-metric router-LSA for graceful shutdown and startup.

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
| `RoutingService.CreateOspfInstance` | gRPC | Per VRF/AFI |
| `RoutingService.GetOspfNeighbors` | gRPC | State and counters |
| `RoutingService.GetOspfLsdb` | gRPC | Summary and detail |
| `routing.ospf.neighbor.up/down` | Event | Area, neighbor, reason |
| `routing.ospf.spf.run` | Event | Duration, nodes, reason |

## 8. Failure handling

| Failure | Behavior |
|---|---|
| Hello/dead timer expiry | Neighbor down, SPF, routes withdrawn |
| Authentication failure | Hello dropped, log rate-limited, alarm after threshold |
| MTU mismatch | ExStart stuck, alarm with corrective hint |
| LSDB overflow | Reject new LSAs, alarm, preserve existing |
| SPF storm | Exponential backoff, alarm if > 10 SPF/s sustained |
| Control-plane restart | Adjacencies re-established; GR (RFC 3623) optional per config |

## 9. Security

- Authentication mandatory on configured interfaces; unauthenticated hello is dropped.
- Max LSA count and max SPF rate per instance.
- Hello rate limiting and neighbor limit per interface.
- OSPF packets are punted with CoPP classification; no dataplane forwarding of protocol traffic.

## 10. Related documents

- `ROUTING.md`, `ISIS.md`, `VRF.md`
- `../09-testing/INTEGRATION_TEST_STRATEGY.md`
