# IPoE Subsystem

> Document ID: VROUTER-SS-SUB-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

IPoE terminates IP-over-Ethernet subscribers using DHCPv4, DHCPv6, and IPv6 Prefix Delegation. The
vRouter can act as a DHCP server for directly connected access networks or as a relay to an external
DHCP server, but not both on the same interface.

## 2. Subscriber identity

| Access type | Identity key | Address binding |
|---|---|---|
| DHCPv4 | `(interface, vlan, client_mac, circuit_id)` | MAC + leased IPv4 |
| DHCPv6 IA_NA | `(interface, vlan, client_mac, DUID)` | DUID + IAID + IPv6 |
| DHCPv6 IA_PD | `(interface, vlan, client_mac, DUID)` | DUID + IAID + prefix |
| Static IPoE | `(interface, vlan, client_mac)` or configured | Configured IP |

Option 82 (DHCPv4) and option 18/37 (DHCPv6) are used as access-line identifiers when present. The
subscriber service validates that the circuit ID maps to a configured access interface/VLAN.

## 3. DHCPv4 flow

```mermaid
sequenceDiagram
  participant CPE
  participant DP as vrouter-dp
  participant SUB as subscriber
  participant RAD as RADIUS
  CPE->>DP: Discover (option 82)
  DP->>SUB: punt
  SUB->>RAD: Access-Request (MAC, circuit-id)
  RAD-->>SUB: Access-Accept (pool, QoS, ACL)
  SUB->>SUB: allocate lease
  SUB->>DP: InstallSession
  SUB-->>CPE: Offer
  CPE->>DP: Request
  DP->>SUB: punt
  SUB-->>CPE: Ack
  SUB->>RAD: Accounting-Start
```

Renew (unicast) and rebind (broadcast) refresh the lease and update accounting. Release removes the
session. Decline marks the address as conflicted for a quarantine period.

## 4. DHCPv6 and PD flow

1. Solicit -> Advertise (server) or relay to upstream.
2. Request -> Reply with IA_NA and/or IA_PD.
3. Renew/Rebind refresh lifetimes.
4. Release frees addresses/prefixes.

Prefix delegation:

- The delegating router allocates a prefix from a configured PD pool.
- A route for the delegated prefix is installed in the subscriber VRF pointing to the CPE link address.
- The prefix is included in the dataplane session entry for downstream lookup.
- On release or expiry, the route and prefix are removed atomically.

## 5. Server vs relay

| Mode | Behavior | Requirements |
|---|---|---|
| Server | vRouter owns pools and leases; authoritative DHCP | Pools configured, lease DB available |
| Relay | Forwards to external DHCP with option 82; learns binding from reply | Upstream server reachable, relay policy |
| Hybrid | Server for some interfaces, relay for others | Per-interface mode |

In relay mode the vRouter installs a session only after observing a successful DHCP Ack/Reply and
validating the assigned address against policy. It does not allocate from a local pool.

## 6. Lease database

| Field | Type | Notes |
|---|---|---|
| lease_id | UUIDv7 | Primary key |
| vrf_id | uint32 | Isolation |
| pool_id | UUID | Source pool |
| address / prefix | inet / cidr | Allocated resource |
| client_mac | macaddr | DHCPv4/v6 |
| duid | bytes | DHCPv6 |
| iaid | uint32 | DHCPv6 |
| state | enum | offered, active, expired, declined, released |
| valid_lifetime | uint32 | Seconds |
| preferred_lifetime | uint32 | DHCPv6 |
| created_at / updated_at | timestamptz | UTC |
| session_id | UUID | Link to subscriber session |

Leases are persisted in PostgreSQL with a unique constraint on `(vrf_id, address)` for active leases.
The in-memory allocator is authoritative during runtime; the database is the recovery source.

## 7. State machine

```mermaid
stateDiagram-v2
  [*] --> Discovering
  Discovering --> Offered: offer sent
  Offered --> Bound: request/ack
  Offered --> Discovering: timeout
  Bound --> Renewing: T1
  Renewing --> Bound: renew ack
  Renewing --> Rebinding: T2
  Rebinding --> Bound: rebind ack
  Rebinding --> Expired: lifetime
  Bound --> Released: release
  Expired --> [*]
  Released --> [*]
```

## 8. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `SubscriberService.GetLeases` | gRPC | Filter by pool, state, MAC |
| `SubscriberService.ReleaseLease` | gRPC | Admin action, audited |
| `SubscriberService.WatchSessions` | gRPC stream | IPoE lifecycle |
| `subscriber.ipoe.bound/expired` | Event | Compliance |
| `subscriber.pool.exhausted` | Event | Alarm |

## 9. Failure handling

| Failure | Behavior |
|---|---|
| DHCP server unreachable (relay) | Retry, then drop; alarm after threshold |
| Pool exhausted | No Offer/Ack; `VR-SUB-3002`; alarm |
| Duplicate address detected | Quarantine address, alarm, do not offer |
| Lease DB unavailable | Use in-memory allocator, spool writes, alarm |
| Subscriber service restart | Restore active leases from DB and checkpoint |
| Dataplane restart | Reinstall sessions from lease/session state |
| Rogue DHCP server | DHCP snooping on access ports; drop server messages from subscriber side |

## 10. Security

- DHCP snooping: only trusted uplink ports may send DHCP server messages.
- Option 82 validation; drop malformed or spoofed circuit IDs.
- Rate limits per interface and MAC.
- RA guard and ND inspection for IPv6.
- Lease quota per interface/MAC to prevent starvation.

## 11. Counters

- Discover/Solicit/Request/Renew/Rebind/Release per interface;
- offers, acks, naks, drops by reason;
- active leases, pool utilization, allocation failures;
- PD prefixes allocated/released;
- rogue DHCP/RA drops.

## 12. Related documents

- `PPPOE.md`, `DHCP.md`, `RADIUS.md`, `IPV6.md`
- `../04-dataplane/SESSION_LOOKUP.md`
- `../03-interfaces/protobuf/subscriber.proto`


## RADIUS group selection for IPoE

For IPoE, the subscriber service uses the trusted ingress attachment and VLAN stack (not a client-supplied option) to select exactly one named RADIUS group before authorization. The group directly contains auth IP/port, accounting IP/port and 802.1Q/QinQ VLAN match definitions. The selected group is stored with the lease/session and remains pinned for accounting continuity. No match or ambiguous VLAN mapping fails closed. See `RADIUS_GROUP_STEERING.md`.
