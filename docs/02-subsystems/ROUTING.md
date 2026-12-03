# Routing Subsystem

> Document ID: VROUTER-SS-RT-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Purpose and scope

The Routing subsystem owns the RIB, route selection, FIB computation, and route programming for IPv4
and IPv6 across all VRFs. It integrates static, connected, BGP, OSPF, and IS-IS sources and provides a
single, deterministic decision process.

Out of scope for v1: MPLS, EVPN, SRv6, policy-based routing beyond route maps, and multicast routing.

## 2. State ownership

| State | Owner | Persistence | Notes |
|---|---|---|---|
| RIB per VRF/AFI | Routing Manager | Checkpoint + replay | Authoritative |
| Protocol adjacencies and LSDB | BGP/OSPF/IS-IS services | Protocol state | Rebuilt from peers |
| Route policy objects | Routing Manager | PostgreSQL | Referenced by ID |
| FIB shadow per VRF/AFI | FIB Manager | Checkpoint | Derived from RIB |
| VRF definitions | VRF Manager | PostgreSQL | Interfaces bound by config |
| Dataplane FIB | `vrouter-dp` | None | Derived, reconciled |

Only the Routing Manager writes the RIB. Protocol services submit candidate routes through an internal
API; they never write the FIB.

## 3. Architecture

```mermaid
flowchart TB
  subgraph Sources
    STATIC[Static/connected]
    BGP[BGP]
    OSPF[OSPF]
    ISIS[IS-IS]
  end
  subgraph RIB["Routing Manager"]
    IMPORT[Import + policy]
    SELECT[Best-path selection]
    RIBT[(RIB per VRF/AFI)]
  end
  subgraph FIB["FIB Manager"]
    RESOLVE[Next-hop resolution]
    ECMP[ECMP group build]
    SHADOW[(FIB shadow)]
    DIFF[Diff + batch]
  end
  STATIC --> IMPORT
  BGP --> IMPORT
  OSPF --> IMPORT
  ISIS --> IMPORT
  IMPORT --> SELECT --> RIBT
  RIBT --> RESOLVE --> ECMP --> SHADOW --> DIFF
  DIFF -->|DataplaneService| DPI[dp-agent]
  DPI --> VPP[VPP FIB]
```

## 4. Route selection

Per prefix, candidates are ordered by:

1. Lowest administrative distance (configurable per source).
2. Lowest protocol metric.
3. For BGP: highest local preference, shortest AS path, lowest origin, lowest MED, eBGP over iBGP,
   lowest IGP cost to next hop, lowest router ID, lowest peer address.
4. For OSPF/IS-IS: lowest cost, then tie-breakers defined by the protocol.
5. Stable final tie-breaker: oldest route, then route ID.

Administrative distance defaults (configurable):

| Source | IPv4 | IPv6 |
|---|---:|---:|
| Connected | 0 | 0 |
| Static | 1 | 1 |
| eBGP | 20 | 20 |
| OSPF | 110 | 110 |
| IS-IS | 115 | 115 |
| iBGP | 200 | 200 |

## 5. Recursive next-hop resolution

- A route with an unresolved next hop is kept in the RIB but not installed in the FIB.
- Resolution walks the RIB of the same VRF up to a configured depth (default 8).
- A resolving route must be a connected or resolved route; loops are detected and rejected.
- When the resolving route changes, all dependent routes are re-evaluated and re-programmed.
- Next-hop reachability via BFD can gate installation (`track bfd`).

## 6. ECMP

- Up to 64 next-hops per prefix (configurable, hardware/table dependent).
- Hash input: source/destination address, protocol, source/destination port, ingress interface,
  and a per-flow seed.
- Hash is stable for a flow; rehash occurs only when the next-hop set changes.
- Unequal-cost multipath is not supported in v1; equal-cost only.
- Per-next-hop counters detect imbalance; a hash-polarization alarm is raised if deviation exceeds 20%.

## 7. VRF

- Each VRF has independent RIB, FIB, interface set, and protocol instances.
- Overlapping prefixes across VRFs are permitted and isolated.
- Route leaking is explicit via import/export route targets in v1 (limited to connected/static/BGP
  communities); no full MPLS VPN.
- The default VRF is `default`; it cannot be deleted.
- Deleting a VRF requires all interfaces and sessions to be removed first; otherwise the commit fails.

## 8. Route policy

Policy objects:

- **Prefix list**: ordered permit/deny with ge/le.
- **Community list**: standard and extended.
- **AS-path list**: regex over AS path.
- **Route map**: match clauses (prefix, community, AS path, next-hop, metric, tag) and set clauses
  (local preference, MED, weight, community, next-hop, tag, metric).
- **Redistribution**: source protocol to target protocol with route map.

Policy evaluation is deterministic and side-effect free. Every route map has a hit counter.

## 9. FIB programming

```mermaid
sequenceDiagram
  participant RIB as Routing Manager
  participant FIB as FIB Manager
  participant DPI as dp-agent
  participant VPP
  RIB->>FIB: RouteUpdate(prefix, best path, generation)
  FIB->>FIB: resolve next hops, build ECMP group
  FIB->>FIB: diff against shadow FIB
  FIB->>DPI: Stage(batch of add/del, generation)
  DPI-->>FIB: staged
  FIB->>DPI: Apply(batch)
  DPI->>VPP: ip_route_add_del / ip6_route_add_del
  VPP-->>DPI: results
  DPI-->>FIB: applied
  FIB->>FIB: commit shadow, emit routing.fib.programmed
```

Properties:

- Batches are bounded (default 1,000 routes) to limit VPP API latency.
- A failed batch leaves the shadow unchanged; the FIB retries with backoff and raises an alarm after
  three failures.
- Withdrawals are applied before additions for the same prefix to avoid transient loops.
- FIB generation is monotonic; stale updates are rejected.

## 10. Convergence

| Event | Target | Mechanism |
|---|---|---|
| Link down (BFD) | <= 150 ms detection, <= 1 s reconvergence | BFD + FIB update |
| BGP peer down | <= 3 s for 10K prefixes | Withdraw + best-path recompute |
| OSPF/IS-IS SPF | <= 500 ms for 10K nodes | Incremental SPF where possible |
| Route addition burst | 10K routes <= 2 s | Batched FIB programming |
| Control-plane restart | <= 5 s | Checkpoint + reconciliation |

Targets are validated by the convergence benchmark in `../05-performance/BENCHMARK_PLAN.md`.

## 11. Graceful restart and reconciliation

- BGP GR (RFC 4724/8205) preserves forwarding during control-plane restart.
- On restart, the Routing Manager loads the checkpoint, re-establishes sessions, and marks routes stale.
- Stale routes remain in the FIB until refreshed or the restart timer expires (default 120 s).
- A full reconciliation compares the RIB-derived FIB with VPP; differences are corrected in batches.
- Reconciliation progress is exposed as `routing.reconcile.progress`.

## 12. Interfaces

| Interface | Type | Direction | Contract |
|---|---|---|---|
| `RoutingService.GetRIB` | gRPC | API to routing | `routing.proto` |
| `RoutingService.GetFIB` | gRPC | API to routing | `routing.proto` |
| `RoutingService.AddStatic` | gRPC | Config to routing | `routing.proto` |
| `RoutingService.WatchRoutes` | gRPC stream | API/telemetry | `routing.proto` |
| `DataplaneService.InstallRoute` | gRPC | FIB to DPI | `dataplane.proto` |
| `routing.route.changed` | Event | Routing to bus | `events.proto` |
| `routing.converged` | Event | Routing to bus | `events.proto` |

## 13. Counters and health

- routes per VRF/AFI/source, best-path changes, withdrawals, FIB add/del failures;
- next-hop resolution failures, ECMP group count, per-next-hop packet/byte counters;
- protocol session counts and convergence timers;
- reconciliation generation delta and duration;
- health: `ready` when FIB generation equals RIB generation.

## 14. Failure handling

| Failure | Behavior |
|---|---|
| Protocol service crash | Routes from that source marked stale, then withdrawn after timer; other sources unaffected |
| FIB programming failure | Retry with backoff, alarm, keep shadow; forwarding uses last known good FIB |
| VPP restart | Full FIB reconciliation from shadow; sessions restored separately |
| Checkpoint corruption | Start with empty RIB, replay config, re-establish protocols, alarm |
| Route table exhaustion | Reject new routes with `VR-RT-5001`, alarm, preserve existing routes |

## 15. Related documents

- `BGP.md`, `OSPF.md`, `ISIS.md`, `VRF.md`, `IPV6.md`
- `../04-dataplane/FIB_DESIGN.md`
- `../03-interfaces/protobuf/routing.proto`
- `../10-decisions/ADR-0005.md`, `ADR-0006.md`
