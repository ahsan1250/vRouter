# Data Flow

> Document ID: VROUTER-AR-007 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Flow inventory

| Flow | Producer | Consumer | Transport | Sync/async | Loss policy |
|---|---|---|---|---|---|
| Management request | CLI/Web/gRPC | `vrouter-api` | HTTPS/gRPC | Sync | Client retry |
| Config commit | API | Config, managers, DPI | gRPC/UDS | Sync transaction | Abort and rollback |
| Subscriber auth | Subscriber | RADIUS | UDP/TLS | Sync with timeout | Retry, then reject |
| Session install | Subscriber | DPI/VPP | gRPC/UDS + binary API | Sync | Retry, then deactivate |
| Data packet | NIC | NIC | Shared memory | Sync | Drop with counters |
| Accounting | Subscriber | RADIUS | UDP | Async | Spool, retry |
| NAT log | VPP | `vrouter-log` | IPFIX/UDP or shared ring | Async | Spool, drop-oldest |
| Compliance record | `vrouter-log` | Broker/ClickHouse | Kafka protocol | Async | At-least-once |
| Counters | VPP stats | Telemetry | Shared memory | Async poll | Last sample lost |
| Events | Services | Telemetry/API | gRPC stream | Async | At-most-once, snapshot |
| Alarms | Telemetry | SNMP/Web | SNMP/WebSocket | Async | Retry |

## 2. PPPoE subscriber login

```mermaid
sequenceDiagram
  participant CPE
  participant DP as vrouter-dp
  participant SUB as vrouter-subscriber
  participant RAD as RADIUS
  participant POL as vrouter-policy
  participant PG as PostgreSQL
  CPE->>DP: PADI (broadcast)
  DP->>SUB: punt PADI
  SUB-->>DP: PADO
  DP-->>CPE: PADO
  CPE->>DP: PADR
  DP->>SUB: punt PADR
  SUB->>SUB: allocate session-id, create state INIT
  SUB-->>DP: PADS
  DP-->>CPE: PADS
  CPE->>DP: LCP Configure-Request
  DP->>SUB: punt LCP
  SUB-->>DP: LCP Configure-Ack
  DP-->>CPE: LCP Configure-Ack
  CPE->>DP: PAP/CHAP auth
  DP->>SUB: punt auth
  SUB->>RAD: Access-Request (username, NAS-ID, session-id)
  RAD-->>SUB: Access-Accept (Framed-IP, pool, QoS, ACL, session-timeout)
  SUB->>PG: reserve address lease
  SUB->>POL: resolve policy (QoS, ACL, NAT)
  POL-->>SUB: policy handles
  SUB->>DP: InstallSession(session-id, keys, policy, generation)
  DP-->>SUB: installed
  SUB->>RAD: Accounting-Start
  SUB-->>CPE: IPCP Configure-Ack / IPv6CP
  CPE->>DP: subscriber traffic
```

Failure branches:

| Branch | State | Action |
|---|---|---|
| RADIUS Reject | `AUTH_REJECTED` | Send LCP terminate, release resources, log |
| RADIUS timeout | `AUTH_PENDING` | Retry per policy, then reject, alarm if all servers down |
| No address available | `ADDRESS_EXHAUSTED` | Reject with configured reason, alarm |
| Duplicate session | `DUPLICATE` | Apply reject or replace policy, log correlation |
| Dataplane install fails | `INSTALL_FAILED` | Release lease, send terminate, alarm |

## 3. IPoE subscriber login (DHCPv4)

```mermaid
sequenceDiagram
  participant CPE
  participant DP as vrouter-dp
  participant SUB as vrouter-subscriber
  participant RAD as RADIUS
  participant PG as PostgreSQL
  CPE->>DP: DHCP Discover
  DP->>SUB: punt DHCP
  SUB->>RAD: Access-Request (MAC, circuit-id, option 82)
  RAD-->>SUB: Access-Accept (pool, QoS, ACL)
  SUB->>PG: allocate lease
  SUB->>DP: InstallSession (IPoE, MAC, IP, policy)
  SUB-->>CPE: DHCP Offer
  CPE->>DP: DHCP Request
  DP->>SUB: punt DHCP
  SUB-->>CPE: DHCP Ack
  SUB->>RAD: Accounting-Start
```

DHCPv6 and PD follow the same pattern with `IA_NA`/`IA_PD`, delegated prefix installation, and
per-prefix routes in the subscriber VRF.

## 4. Upstream and downstream forwarding

```mermaid
flowchart LR
  subgraph Up["Upstream: subscriber to Internet"]
    U1[PPPoE/IPoE frame] --> U2[bng-input: access port, VLAN]
    U2 --> U3[bng-subscriber: key = session-id or src-IP]
    U3 --> U4[ACL ingress]
    U4 --> U5[NAT44/CGNAT/PBA]
    U5 --> U6[FIB lookup in VRF]
    U6 --> U7[QoS egress policy]
    U7 --> U8[rewrite + uplink TX]
  end
  subgraph Down["Downstream: Internet to subscriber"]
    D1[IP packet] --> D2[FIB lookup in VRF]
    D2 --> D3[ACL ingress]
    D3 --> D4[NAT44 reverse lookup]
    D4 --> D5[bng-subscriber: key = dst-IP]
    D5 --> D6[QoS subscriber policy]
    D6 --> D7[PPPoE/IPoE encapsulation]
    D7 --> D8[access port TX]
  end
```

Key ordering constraints:

- Upstream NAT occurs after ACL and before FIB lookup, because the outside source address changes the
  route lookup only if policy routing uses the translated source.
- Downstream FIB lookup occurs before NAT reverse lookup, because the outside destination address is
  routed to the NAT pool before translation.
- QoS classification uses the subscriber policy resolved at session install; no policy lookup on the
  per-packet path beyond a handle.
- Session lookup and FIB lookup are independent tables; both must hit for forwarding.

## 5. NAT/CGNAT and compliance logging

```mermaid
sequenceDiagram
  participant DP as vrouter-dp
  participant COL as vrouter-log
  participant RP as Broker
  participant CH as ClickHouse
  participant API as vrouter-api
  DP->>DP: allocate block/port (PBA) or mapping (DET44)
  DP->>COL: IPFIX NAT event (async, batched)
  COL->>COL: normalize, validate, assign event_id
  COL->>RP: produce keyed by subscriber_id
  RP->>CH: consume and insert
  API->>CH: query by subscriber/IP/port/time
  CH-->>API: rows
  Note over DP,COL: If collector is down, VPP ring fills; drop-oldest with counter
```

Guarantees:

- Forwarding never waits for log delivery.
- Every allocation and release is logged at least once; deduplication uses `event_id`.
- Loss is detectable: dataplane ring drop counters and collector sequence gaps are exported.
- The log pipeline is described in `../07-compliance/CGNAT_LOGGING.md`.

## 6. RADIUS CoA

```mermaid
sequenceDiagram
  participant RAD as RADIUS
  participant SUB as vrouter-subscriber
  participant POL as vrouter-policy
  participant DP as vrouter-dp
  RAD->>SUB: CoA-Request (session-id, new QoS/ACL)
  SUB->>SUB: validate, correlate session
  SUB->>POL: resolve new policy
  POL->>DP: Stage policy swap (shadow)
  DP-->>POL: staged
  POL->>DP: Commit swap
  DP-->>POL: applied atomically
  SUB->>RAD: CoA-ACK
  SUB->>SUB: emit qos.policy.changed
```

If any step fails, the old policy remains active and the CoA is NAKed with the error cause.

## 7. Configuration change flow

The full commit sequence is in `SYSTEM_ARCHITECTURE.md` section 5. Data ownership during the flow:

| Phase | Authoritative copy | Dataplane state |
|---|---|---|
| Candidate edit | Config candidate | Unchanged |
| Validation | Config candidate | Unchanged |
| Prepare | Config candidate + manager staged objects | Unchanged |
| Apply | Config running (after success) | New generation |
| Rollback | Config running (previous) | Previous generation |

## 8. Failure flows

| Scenario | Flow behavior |
|---|---|
| RADIUS unavailable | New auth retries then fails; existing sessions and accounting spool continue |
| Dataplane restart | Traffic drops; control plane restores sessions and FIB before ready |
| Subscriber service restart | Existing dataplane sessions forward; new auth queues briefly or fails |
| Database unavailable | Config writes rejected; accounting spooled; reads served from cache |
| Log pipeline unavailable | VPP ring buffers then drops oldest; loss counter and alarm |
| BGP peer down | BFD detects, routes withdrawn, alternate path used |
| NTP drift | Timestamps use local clock with drift alarm; log ordering uses monotonic sequence |

## 9. Related documents

- `SYSTEM_ARCHITECTURE.md`
- `../02-subsystems/PPPOE.md`, `../02-subsystems/IPOE.md`, `../02-subsystems/RADIUS.md`
- `../04-dataplane/PACKET_PIPELINE.md`
- `../07-compliance/CGNAT_LOGGING.md`


## RADIUS group selection before authentication

```mermaid
flowchart TD
  A[PPPoE or IPoE ingress] --> B[Read access attachment and VLAN stack]
  B --> C[Rust RADIUS Group Resolver]
  C --> D{Exactly one named group?}
  D -- No match or ambiguity --> E[Fail closed; emit reason and alarm]
  D -- Yes --> F[Group authentication IP and port]
  F --> G[Access-Accept / Reject]
  G --> H[Global Filter-Id to QoS/HQoS registry]
  H --> I[Install subscriber session and pin group identity]
  I --> J[Accounting to pinned group's accounting IP and port]
```

Each named group directly defines its auth endpoint, accounting endpoint and 802.1Q/QinQ VLAN matches. The selected group is pinned for the session lifetime; Accounting Start/Interim/Stop must not drift to a different group after a configuration change. See `../02-subsystems/RADIUS_GROUP_STEERING.md`.
