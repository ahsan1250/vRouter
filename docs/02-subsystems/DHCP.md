# DHCP Subsystem

> Document ID: VROUTER-SS-SUB-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

DHCPv4 (RFC 2131) and DHCPv6 (RFC 8415) server and relay behavior for IPoE subscribers, including
IPv6 Prefix Delegation (RFC 3633). DHCP is not used for PPPoE subscribers.

## 2. Modes

| Mode | Ownership | Lease source | Use case |
|---|---|---|---|
| Server | vRouter | Local pool + PostgreSQL | Directly connected access |
| Relay | External server | Learned from ACK/Reply | Centralized DHCP |
| Proxy | External server | Learned, with local policy | Wholesale/transition |

A single interface uses exactly one mode. Mixing modes on one interface is rejected at commit.

## 3. Pools and allocation

| Pool attribute | Description |
|---|---|
| name, VRF | Unique scope |
| prefix / range | IPv4 range, IPv6 prefix, PD prefix |
| gateway | Default gateway for subscribers |
| DNS/NTP | Options 6/42, DHCPv6 23/56 |
| lease time | Valid/preferred lifetimes |
| reservations | MAC/DUID to address/prefix |
| exclude | Addresses never allocated |
| utilization thresholds | Warning/critical alarms |

Allocation algorithm:

1. Reservation match by MAC/DUID.
2. Least-recently-used free address from the pool's free list.
3. If exhausted, check expired leases past their hold time.
4. If still exhausted, return no address and raise `subscriber.pool.exhausted`.

Free lists are in-memory bitmaps per pool; the database is authoritative for recovery. Allocation is
atomic per pool shard.

## 4. DHCPv4 message handling

| Message | Server action | Relay action |
|---|---|---|
| Discover | Offer from pool or reservation | Forward with option 82 |
| Request | Ack or Nak | Forward |
| Decline | Quarantine address, alarm | Forward |
| Release | Free lease, terminate session | Forward |
| Inform | Ack with options, no lease | Forward |
| Offer/Ack/Nak | Not applicable | Forward to client |

Option 82 handling: insert on relay ingress, validate on server, echo on egress. Circuit ID encodes
interface/VLAN; remote ID encodes access node identity.

## 5. DHCPv6 message handling

| Message | Server action |
|---|---|
| Solicit | Advertise with IA_NA/IA_PD |
| Request | Reply with bindings |
| Renew | Extend lifetimes |
| Rebind | Extend if binding valid |
| Release | Free bindings |
| Decline | Quarantine address/prefix |
| Information-request | Reply with options only |

DHCPv6 uses DUID + IAID as the client key. Prefix delegation allocates from a PD pool and installs a
route to the CPE link-local or global address.

## 6. Lease lifecycle

```mermaid
stateDiagram-v2
  [*] --> Free
  Free --> Offered: offer/advertise
  Offered --> Active: request/reply
  Offered --> Free: timeout
  Active --> Renewing: T1
  Renewing --> Active: renew
  Renewing --> Rebinding: T2
  Rebinding --> Active: rebind
  Rebinding --> Expired: lifetime
  Active --> Released: release
  Expired --> Free: hold time
  Released --> Free: hold time
  Active --> Declined: decline
  Declined --> Free: quarantine
```

Hold time defaults: 300 s for expired/released, 3600 s for declined. Values are configurable.

## 7. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `SubscriberService.GetPools` | gRPC | Utilization and limits |
| `SubscriberService.GetLeases` | gRPC | Filter and paginate |
| `SubscriberService.ReleaseLease` | gRPC | Audited |
| `subscriber.pool.utilization` | Event | Warning/critical |
| `subscriber.dhcp.conflict` | Event | Duplicate address detected |

## 8. Failure handling

| Failure | Behavior |
|---|---|
| Pool exhausted | No Offer/Ack; alarm; existing leases unaffected |
| Database unavailable | In-memory allocation continues; writes spooled; alarm |
| Relay server unreachable | Retry, drop after timeout; alarm |
| Duplicate address | Quarantine, alarm, do not allocate |
| DHCP snooping violation | Drop, count, log |
| Restart | Reload active leases from DB; reconcile dataplane sessions |
| Clock change | Lease times use monotonic clock; wall clock only for display |

## 9. Security

- DHCP snooping on access ports; server messages only from trusted ports.
- Option 82 validation and anti-spoofing.
- Rate limits per interface/MAC.
- RA guard and ND inspection.
- Lease quota per MAC/interface.
- No DHCP options that could redirect subscriber traffic without policy approval.

## 10. Related documents

- `IPOE.md`, `RADIUS.md`, `IPV6.md`
- `../04-dataplane/SESSION_LOOKUP.md`
- `../03-interfaces/protobuf/subscriber.proto`
