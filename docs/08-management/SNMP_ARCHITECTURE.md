# SNMP Architecture

> Document ID: VROUTER-MG-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

Native SNMP agent supporting SNMPv2c and SNMPv3 (USM authPriv), standard MIB-II modules, routing MIBs,
and vRouter-specific MIBs for subscribers, NAT, QoS, and dataplane counters.

## 2. Agent architecture

```mermaid
flowchart LR
  NMS[SNMP manager] -->|UDP 161| AG[vrouter-telemetry SNMP agent]
  AG --> CACHE[OID cache]
  CACHE --> SVC[service gRPC]
  CACHE --> STATS[VPP stats segment]
  AG -->|UDP 162 traps| NMS
  AG --> VACM[VACM views]
  AG --> USM[USM users]
```

- The agent runs inside `vrouter-telemetry`, not in the dataplane.
- OID values are served from a cache refreshed on a schedule (default 5 s for counters, 30 s for config).
- A GET does not trigger a VPP API call; it reads the cache.
- SNMP is rate-limited and isolated from other telemetry.

## 3. MIB modules

| MIB | Coverage |
|---|---|
| SNMPv2-MIB | sysDescr, sysUpTime, sysName, sysLocation, sysContact |
| IF-MIB | ifTable, ifXTable, ifStack, counters, status |
| IP-MIB | ipAddrTable, ipRouteTable, ipNetToMedia |
| IPV6-MIB | ipv6IfTable, ipv6RouteTable, ipv6AddrTable |
| TCP-MIB / UDP-MIB | connection counts, listener stats |
| BGP4-MIB | peer state, prefixes, timers |
| OSPF-MIB | areas, neighbors, LSDB counts |
| ISIS-MIB (where applicable) | levels, adjacencies |
| VROUTER-MIB | system, subscriber, PPPoE, IPoE, NAT, CGNAT, PBA, QoS, dataplane |
| VROUTER-NOTIFICATION-MIB | traps |

## 4. VROUTER-MIB objects (excerpt)

| OID | Object | Type | Notes |
|---|---|---|---|
| 1.3.6.1.4.1.99999.1.1 | vrouterVersion | string | Build/version |
| ...1.2 | vrouterHealth | enum | ok/degraded/critical |
| ...2.1 | vrouterSessionCount | gauge | Active sessions |
| ...2.2 | vrouterSessionSetupRate | gauge | Per second |
| ...2.3 | vrouterSessionTeardownRate | gauge | Per second |
| ...3.1 | vrouterPppoeSessionCount | gauge | PPPoE |
| ...3.2 | vrouterIpoeSessionCount | gauge | IPoE |
| ...4.1 | vrouterNatSessionCount | gauge | NAT sessions |
| ...4.2 | vrouterCgnatBlockCount | gauge | PBA blocks |
| ...4.3 | vrouterCgnatPortUtilization | gauge | Percent |
| ...5.1 | vrouterQosDropCount | counter64 | Drops |
| ...6.1 | vrouterDpRxPackets | counter64 | Dataplane |
| ...6.2 | vrouterDpTxPackets | counter64 | Dataplane |
| ...6.3 | vrouterDpDropPackets | counter64 | Dataplane |
| ...7.1 | vrouterLogLossCount | counter64 | Compliance loss |

The private enterprise number `99999` is an **unregistered placeholder**, not an assigned PEN. It must
not be used in production. Obtain or verify an IANA Private Enterprise Number, replace the base OID,
and regenerate the MIBs before release. Until then, SNMP registration is incomplete and must be stated
as a known limitation.

## 5. Traps and notifications

| Trap | Trigger | Severity |
|---|---|---|
| vrouterServiceDown | Critical process down | Critical |
| vrouterServiceRestart | Repeated restart | Major |
| vrouterLinkDown/Up | Interface state change | Major |
| vrouterBgpPeerDown | BGP session down | Major |
| vrouterOspfNeighborDown | OSPF neighbor down | Major |
| vrouterSessionThreshold | Session usage > 80/90% | Warning/Critical |
| vrouterPoolExhausted | Address/NAT pool exhausted | Critical |
| vrouterCpuHigh | CPU > 90% for 10 s | Major |
| vrouterMemoryHigh | Memory > 90% | Major |
| vrouterLogLoss | Log loss > 0.01% | Major |
| vrouterIntegrityFailure | Audit chain failure | Critical |
| vrouterConfigChange | Commit/rollback | Info |

Traps include `sysUpTime`, `snmpTrapOID`, and a correlation ID. Trap storms are suppressed with a
per-trap rate limit and a summary trap.

## 6. SNMPv3 security

- USM users with auth (SHA-2) and priv (AES).
- VACM views restrict OIDs per group: `read-only`, `operator`, `admin`.
- v2c communities disabled by default; if enabled, read-only and source-ACL restricted.
- Engine ID persisted; changes audited.
- No community strings in logs or config exports.

## 7. Scale and efficiency

| Metric | Target |
|---|---:|
| Interfaces | 10,000 |
| OIDs served | 500,000 |
| GET latency p99 | <= 50 ms |
| GETBULK efficiency | 50 rows per request |
| Trap rate | 1,000/s with suppression |
| Cache refresh | 5 s counters, 30 s config |

- Use GETBULK for tables; avoid per-row GET.
- Cache counters; do not query VPP per OID.
- Large tables are paginated by the manager; the agent returns `endOfMibView` correctly.
- High-cardinality subscriber tables are indexed by session ID and limited per request.

## 8. Failure handling

| Failure | Behavior |
|---|---|
| Service gRPC unavailable | Serve cached values; mark stale; alarm |
| VPP stats unavailable | Serve last values; staleness flag |
| Trap destination unreachable | Queue bounded, then drop; counter |
| Invalid community/user | Drop, count, rate-limited log |
| OID not found | `noSuchObject`/`noSuchInstance` |
| Agent overload | Rate-limit, drop low-priority requests |

## 9. Related documents

- `TELEMETRY.md`
- `../03-interfaces/API_CATALOG.md`
- `../10-decisions/ADR-0018.md`
