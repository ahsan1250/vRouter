# PPPoE Subsystem

> Document ID: VROUTER-SS-SUB-001 | Version: 0.1.1-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-05

## 1. Scope

PPPoE access per RFC 2516, including discovery, PPP negotiation, authentication, IPv4/IPv6CP, and
session teardown. PPPoE is terminated on the vRouter; it is not relayed to an external BRAS.

## 2. Session identity

A session is uniquely identified by:

- `session_id` (local, 64-bit, never reused within a boot epoch);
- `access_interface` and `access_vlan`/`qinq`;
- `client_mac`;
- `pppoe_session_id` (16-bit, unique per client MAC and interface);
- `username` after authentication;
- `subscriber_id` (stable, derived from username + realm + NAS-ID).

The dataplane upstream key is `(vrf_id, pppoe_session_id, client_mac)`; the downstream key is
`(vrf_id, subscriber_ip)`.

## 3. State machine

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> PADI_Sent: PADI received
  PADI_Sent --> PADO_Sent: offer selected
  PADO_Sent --> PADR_Wait: PADO transmitted
  PADR_Wait --> PADS_Sent: PADR received
  PADS_Sent --> LCP: session created
  LCP --> Authenticating: LCP Opened
  Authenticating --> IPCP: auth success
  Authenticating --> Terminating: auth failure
  IPCP --> Installing: IPCP/IPv6CP negotiated
  Installing --> Active: dataplane session installed
  Installing --> Terminating: install failure
  Active --> Terminating: PADT, idle, admin, link down
  Terminating --> Idle: resources released
```

### 3.1 Discovery

| Message | Direction | Handling |
|---|---|---|
| PADI | CPE to vRouter | Punt to subscriber service; validate access interface/VLAN; create pending discovery |
| PADO | vRouter to CPE | Sent with offered service name, AC name, session ID 0 |
| PADR | CPE to vRouter | Match pending discovery; allocate PPPoE session ID |
| PADS | vRouter to CPE | Confirm session ID; create PPP state |
| PADT | Either | Terminate session; no response |

Discovery rate limiting: per interface and per client MAC, default 100 PADI/s and 10 sessions/s.

### 3.2 PPP negotiation

| Phase | Protocol | Success | Failure |
|---|---|---|---|
| Link | LCP | Opened | Terminate, release |
| Auth | PAP/CHAP | Accept | Terminate, log reason |
| Network | IPCP / IPv6CP | Address/interface-ID assigned | Terminate, release |
| Optional | CCP, IPV6CP | Negotiated | Ignore unsupported options |

LCP options: MRU (default 1492), authentication protocol, magic number, echo interval. Unsupported
options are rejected per RFC 1661.

## 4. Authentication flow

```mermaid
sequenceDiagram
  participant CPE
  participant DP as vrouter-dp
  participant SUB as subscriber
  participant RAD as RADIUS
  CPE->>DP: PADI
  DP->>SUB: discovery
  SUB-->>DP: PADO
  DP-->>CPE: PADO
  CPE->>DP: PADR
  DP->>SUB: session request
  SUB-->>DP: PADS + session id
  CPE->>DP: LCP ConfReq
  DP->>SUB: LCP
  SUB-->>DP: LCP ConfAck
  CPE->>DP: PAP/CHAP
  DP->>SUB: credentials
  SUB->>RAD: Access-Request
  RAD-->>SUB: Access-Accept/Reject
  SUB->>DP: InstallSession
  SUB-->>CPE: IPCP ConfAck
  SUB->>RAD: Accounting-Start
```

CHAP challenge is generated per session with a cryptographic random value; the response is verified by
RADIUS, not locally, unless a local fallback user database is configured.

## 5. Address assignment

- RADIUS `Framed-IP-Address` takes precedence.
- `Framed-Pool` selects a configured pool; the pool allocator returns the first free address.
- `Framed-IPv6-Prefix` and `Delegated-IPv6-Prefix` are supported.
- If no address is provided and no pool is configured, the session is rejected with
  `VR-SUB-3002`.
- Address leases are written to PostgreSQL before the session is marked active.

## 6. Policy binding

On Access-Accept, the subscriber service resolves:

- QoS policy (rate limits, classes, hierarchy);
- ACL policy (ingress/egress);
- NAT policy (pool, PBA/DET44, static mapping);
- session timeout and idle timeout;
- accounting interim interval;
- walled-garden or redirect policy (if configured).

Policies are resolved to numeric handles; the dataplane stores handles, not strings.

## 7. Session table and memory

| Structure | Size per session | 100K sessions |
|---|---:|---:|
| Control-plane session record | ~1.5 KB | ~150 MB |
| RADIUS transaction state | ~0.5 KB | ~50 MB |
| Dataplane session entry | ~256 B | ~25 MB |
| QoS hierarchy state | ~512 B | ~50 MB |
| Timers and indexes | ~256 B | ~25 MB |
| **Total working set** | **~3 KB** | **~300 MB** |

Plus fixed overhead for shards, hash tables, and buffers. The budget is reconciled in
`../05-performance/MEMORY_BUDGET.md`.

## 8. Timers

| Timer | Default | Action |
|---|---:|---|
| PADI retry | 3 s x 3 | Drop pending discovery |
| PADO wait | 5 s | Drop pending offer |
| LCP echo | 30 s | Terminate after 3 missed |
| Auth timeout | 30 s | Terminate |
| IPCP timeout | 30 s | Terminate |
| Session timeout | RADIUS value | Terminate with reason |
| Idle timeout | RADIUS/config value | Terminate if no packets |
| Accounting interim | 300 s | Send interim update |

Timers are per-shard timing wheels; expiry is batched.

## 9. Duplicate session handling

| Policy | Behavior |
|---|---|
| `reject` (default) | New session rejected with `VR-SUB-3004`; existing session untouched |
| `replace` | Existing session terminated with reason `duplicate-login`; new session activated |
| `allow` | Multiple sessions permitted; correlation ID links them |

Duplicate detection key is `(username, nas_id)` or `(username, realm)` per configuration. The decision is
logged and audited.

## 10. Teardown

Triggers: PADT, LCP terminate, idle timeout, session timeout, admin disconnect, CoA disconnect, link
down, dataplane session loss, resource exhaustion.

Order:

1. Mark session `Terminating`, stop new accounting.
2. Send Accounting-Stop (unless the session never started).
3. Remove dataplane session and release QoS/NAT/ACL handles.
4. Release address lease.
5. Send PADT if the CPE did not initiate.
6. Emit `subscriber.session.terminated` and write the compliance record.

## 11. Failure handling

| Failure | Behavior |
|---|---|
| RADIUS timeout | Retry 3x with backoff, then reject; alarm if all servers down |
| RADIUS reject | LCP terminate, release, log reason |
| Address pool exhausted | Reject with `VR-SUB-3002`, alarm |
| Dataplane install failure | Release lease, terminate, alarm |
| Subscriber service restart | Sessions restored from checkpoint; new auth paused |
| Dataplane restart | Sessions restored from checkpoint; PPP state not renegotiated |
| Duplicate MAC with different session | Apply duplicate policy, log |
| PADT spoofing | Validate source MAC and session ID; drop mismatches |

## 12. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `SubscriberService.ListSessions` | gRPC | Filter by type, interface, VLAN/QinQ, RADIUS group, username, IP, MAC, state |
| `SubscriberService.DisconnectSession` | gRPC | Admin or CoA initiated |
| `SubscriberService.WatchSessions` | gRPC stream | Lifecycle events |
| `DataplaneService.InstallSession` | gRPC | DPI |
| `DataplaneService.RemoveSession` | gRPC | DPI |
| `subscriber.pppoe.discovery` | Event | Rate-limited |
| `subscriber.session.activated/terminated` | Event | Compliance |

## 13. Counters

- PADI/PADO/PADR/PADS/PADT sent/received/dropped;
- LCP/IPCP/IPv6CP negotiation success/failure by reason;
- auth success/reject/timeout;
- active sessions, session setup rate, teardown rate;
- duplicate detections by policy;
- per-interface discovery rate and drops.

## 14. Security

- Discovery rate limits per interface and MAC.
- PPPoE session ID randomization to reduce prediction.
- CHAP challenge randomness from the kernel CSPRNG.
- No credentials in logs; username is logged, password is never logged.
- PADT source validation.
- CoPP for discovery and PPP control traffic.

## 15. Test coverage

- Discovery conformance (PADI/PADO/PADR/PADS/PADT).
- LCP option negotiation and rejection.
- PAP/CHAP success/failure/timeout.
- IPCP/IPv6CP address assignment.
- Duplicate login policies.
- 100K session scale and churn.
- RADIUS failover and CoA.
- Dataplane restart recovery.

## 16. Related documents

- `IPOE.md`, `RADIUS.md`, `DHCP.md`
- `../04-dataplane/SESSION_LOOKUP.md`
- `../03-interfaces/protobuf/subscriber.proto`
- `../10-decisions/ADR-0007.md`, `ADR-0008.md`


## RADIUS group selection for PPPoE

Before sending Access-Request, the subscriber service resolves the PPPoE session's trusted access interface and received VLAN stack against the configured named RADIUS groups. The match supports single-tag 802.1Q and QinQ outer-S/inner-C VLAN tuples. Exactly one group must match; no match or ambiguous configuration fails closed. The selected group supplies auth IP/port and is pinned in the session so Accounting Start/Interim/Stop use its accounting IP/port. See `RADIUS_GROUP_STEERING.md`.
