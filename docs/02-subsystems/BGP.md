# BGP Subsystem

> Document ID: VROUTER-SS-RT-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

BGP-4 (RFC 4271) with multiprotocol extensions (RFC 4760) for IPv4 unicast, IPv6 unicast, and
VPNv4/VPNv6 only where VRF route leaking requires it in v1. EVPN, flowspec, and labeled unicast are out
of scope.

## 2. Session model

| State | Entry condition | Exit condition |
|---|---|---|
| Idle | Configured, no transport | Connect timer or admin enable |
| Connect | TCP connect in progress | TCP up -> OpenSent; timeout -> Active |
| Active | Retry listen/connect | TCP up -> OpenSent; timeout -> Connect |
| OpenSent | OPEN sent | Valid OPEN -> OpenConfirm; error -> Idle |
| OpenConfirm | Keepalive sent | Keepalive received -> Established; hold timer -> Idle |
| Established | Session up | Hold timer, notification, admin down -> Idle |

Timers: connect retry (default 30 s), hold (default 90 s), keepalive (hold/3), idle hold (default 5 s).
All are configurable per peer group.

## 3. Data model

- **Peer**: address, remote AS, local AS, eBGP/iBGP, authentication, timers, AFI/SAFI activation,
  policy in/out, BFD, GR, TTL security.
- **Peer group**: template inherited by peers.
- **Adj-RIB-In**: per peer, per AFI/SAFI, pre-policy.
- **Loc-RIB**: per VRF/AFI, post-policy best paths.
- **Adj-RIB-Out**: per peer, per AFI/SAFI, post-export-policy.
- **Update groups**: peers with identical outbound policy share a generated update stream.

## 4. Path selection

Order: highest weight (local) -> highest local preference -> locally originated -> shortest AS path ->
lowest origin (IGP < EGP < incomplete) -> lowest MED (same neighbor AS) -> eBGP over iBGP -> lowest IGP
metric to next hop -> lowest router ID -> lowest peer address. Multipath is enabled per AFI with a
configurable maximum (default 8, max 64) and requires identical AS path, origin, MED, and next-hop
reachability class.

## 5. Policy and attributes

Supported attributes: ORIGIN, AS_PATH, NEXT_HOP, MED, LOCAL_PREF, ATOMIC_AGGREGATE, AGGREGATOR,
COMMUNITIES, EXTENDED_COMMUNITIES, MP_REACH_NLRI, MP_UNREACH_NLRI, LARGE_COMMUNITIES, CLUSTER_LIST,
ORIGINATOR_ID. Unknown optional transitive attributes are preserved.

Policy hooks:

- import: prefix list, AS-path list, community list, route map;
- export: route map with attribute mutation;
- per-peer maximum prefixes with warning and shutdown thresholds;
- default-originate, allowas-in, remove-private-as, as-override where configured.

## 6. Update handling

- Updates are parsed into a staging buffer; a malformed update triggers a NOTIFICATION and session reset.
- Prefix limits are enforced before RIB insertion.
- Damping is disabled by default; if enabled, it uses a bounded history and is per-peer.
- Withdrawals are processed before announcements in the same update batch.
- Route refresh (RFC 2918) is supported; soft reconfiguration is not required.

## 7. Graceful restart

- Capability negotiation per RFC 4724; restart time advertised (default 120 s).
- On restart, routes are marked stale and retained in the FIB until refreshed or the timer expires.
- End-of-RIB markers are tracked per AFI/SAFI.
- Long-lived graceful restart is out of scope.

## 8. Scale targets

| Metric | Target |
|---|---:|
| Peers per instance | 256 |
| IPv4 prefixes | 2,000,000 |
| IPv6 prefixes | 1,000,000 |
| Paths per prefix | 64 |
| Update rate | 50,000 prefixes/s (withdrawal-heavy) |
| Convergence after peer loss | <= 3 s for 10K prefixes |

Targets are validated by `../05-performance/BENCHMARK_PLAN.md`; memory implications are in
`../05-performance/MEMORY_BUDGET.md`.

## 9. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `RoutingService.CreateBgpPeer` | gRPC | Config commit path |
| `RoutingService.GetBgpPeers` | gRPC | Summary and detail |
| `RoutingService.ResetBgpPeer` | gRPC | Admin action, audited |
| `routing.bgp.peer.up/down` | Event | Includes peer, reason, duration |
| `routing.bgp.prefix.threshold` | Event | Warning and critical thresholds |

## 10. Failure handling

| Failure | Behavior |
|---|---|
| TCP disconnect | Session to Idle/Active, routes withdrawn after hold timer unless GR |
| Hold timer expiry | NOTIFICATION, session reset, withdraw |
| Malformed update | NOTIFICATION with subcode, session reset, log |
| Max-prefix exceeded | Warning, then shutdown per policy; alarm |
| BFD down | Session reset immediately if `bfd strict` |
| RIB exhaustion | Reject new prefixes, alarm, keep existing |
| Control-plane restart | GR if negotiated; otherwise peers reconverge |

## 11. Security

- TCP MD5 (RFC 2385) and TCP-AO (RFC 5925) where the kernel/VPP stack supports it.
- TTL security (GTSM) for eBGP.
- Maximum prefixes and update rate limits per peer.
- Inbound prefix filters are mandatory by policy for eBGP; a commit warning is raised if absent.
- BGP listener binds only to configured addresses; no default listen on all interfaces.

## 12. Related documents

- `ROUTING.md`, `VRF.md`, `IPV6.md`
- `../03-interfaces/protobuf/routing.proto`
- `../09-testing/INTEGRATION_TEST_STRATEGY.md`
