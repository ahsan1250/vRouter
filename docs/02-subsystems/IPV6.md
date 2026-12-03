# IPv6 Subsystem

> Document ID: VROUTER-SS-IPV6-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

Native IPv6 forwarding, addressing, neighbor discovery, router advertisement, DHCPv6/PD, dual-stack
subscriber sessions, and the selected transition mechanisms (464XLAT/NAT64/DNS64 per A-02).

Out of scope: DS-Lite, MAP-E, MAP-T, IPv6-in-IPv4 tunnels other than 464XLAT, and NAT66.

## 2. Addressing model

| Object | Description |
|---|---|
| Interface address | Global unicast, link-local (auto), anycast |
| Subscriber IA_NA | /128 or delegated /64 on the access link |
| Subscriber PD | /48-/64 delegated prefix, routed to CPE |
| Loopback | Stable router ID and management address |
| NAT64 pool | IPv4 pool used for translated traffic |
| CLAT source | 192.0.0.0/29 per RFC 7335 |

Address assignment priority:

1. RADIUS `Framed-IPv6-Prefix` / `Delegated-IPv6-Prefix`.
2. Local pool (IA_NA / PD).
3. SLAAC from RA (IPoE only, if configured).

## 3. Neighbor discovery and RA

- ND (RFC 4861) is punted to the subscriber service; neighbor cache is in the dataplane with a bounded
  size and aging.
- RA (RFC 4861) is sent per interface with configurable prefix, MTU, M/O flags, and lifetimes.
- RA guard: subscriber-originated RAs are dropped on access ports.
- NS/NA snooping builds the binding table for IPoE static and SLAAC cases.
- Duplicate Address Detection (DAD) is supported; conflicts are logged and the address is quarantined.

## 4. Dual-stack session

A PPPoE or IPoE session may carry IPv4 and IPv6 simultaneously. The session record holds:

- IPv4 address and lease;
- IPv6 IA_NA address(es);
- delegated prefix(es);
- separate accounting counters per family;
- one QoS/NAT policy binding with per-family overrides.

IPv6-only and IPv4-only sessions are permitted by policy. A dual-stack session is not torn down if one
family fails unless `require_both` is configured.

## 5. Routing

- IPv6 static, connected, BGP, OSPFv3, and IS-IS.
- FIB lookup uses the 128-bit prefix trie; /128 host routes for subscribers and /48-/64 routes for PD.
- ECMP up to 64 next hops.
- Link-local next hops require an interface scope; the FIB key includes the egress interface.
- IPv6 fragmentation is handled in the slow path with a bounded reassembly queue; oversized packets
  generate ICMPv6 Packet Too Big.

## 6. 464XLAT and NAT64

```mermaid
flowchart LR
  subgraph Subscriber
    APP[IPv6 app] --> CLAT[CLAT 464XLAT]
  end
  CLAT -->|IPv6| V6[vRouter ingress]
  V6 --> NAT64[NAT64 + DNS64]
  NAT64 -->|IPv4| NET[IPv4 Internet]
```

- CLAT is outside the vRouter (CPE or host); the vRouter provides NAT64.
- NAT64 uses RFC 6052 prefix (default 64:ff9b::/96) and a configured IPv4 pool.
- DNS64 synthesizes AAAA from A when no AAAA exists; the resolver is configured and monitored.
- Stateful NAT64 mappings are logged with the same schema as CGNAT, tagged `translation=nat64`.
- Stateless NAT46 is not performed by the vRouter; the CLAT handles it.

## 7. Security

- RA guard, ND inspection, DHCPv6 snooping.
- IPv6 ACLs with extension-header-aware parsing; hop-by-hop and routing headers are filtered by default.
- No Router Advertisement from subscriber ports.
- ICMPv6 rate limiting (NS/NA/RS/RA/DAD) with per-interface budgets.
- Fragmentation limits and overlap rejection.
- Source address validation (uRPF) for IPv6, strict or loose per interface.

## 8. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `RoutingService.GetIpv6Routes` | gRPC | RIB/FIB views |
| `SubscriberService.GetIpv6Bindings` | gRPC | IA_NA/PD |
| `subscriber.ipv6.prefix.delegated` | Event | Compliance |
| `routing.ipv6.ra.sent` | Event | Rate-limited |

## 9. Counters

- ND/RA/NS/NA/RS/DAD sent/received/dropped;
- IPv6 routes and next hops;
- PD prefixes allocated/released;
- NAT64 translations, pool utilization, DNS64 failures;
- ICMPv6 errors generated and rate-limited.

## 10. Failure handling

| Failure | Behavior |
|---|---|
| DAD conflict | Quarantine address, log, do not assign |
| RA guard violation | Drop, count, alarm after threshold |
| PD pool exhausted | Reject PD, keep IA_NA if available |
| NAT64 pool exhausted | Drop new flows, alarm, existing flows continue |
| DNS64 unavailable | New synthesis fails; cached entries continue |
| Fragmentation queue full | Drop, ICMPv6 PTB where possible, count |

## 11. Related documents

- `IPOE.md`, `PPPOE.md`, `NAT44.md`, `CGNAT.md`
- `../04-dataplane/FIB_DESIGN.md`
- `../10-decisions/ADR-0022.md`
