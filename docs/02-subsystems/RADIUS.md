# RADIUS Subsystem

> Document ID: VROUTER-SS-AAA-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Scope

RADIUS client functionality for authentication, authorization, accounting, Change of Authorization
(CoA), and Disconnect-Message (DM). Supported standards: RFC 2865, 2866, 2868, 2869, 3579, 5176.

The vRouter does not implement a RADIUS server in v1.

## 2. Server model

| Object | Attributes |
|---|---|
| RADIUS server | host, port (1812/1813), shared secret, timeout, retries, priority, TLS profile |
| Server group | ordered servers, failover policy, dead-time, probe interval |
| Realm | suffix/prefix match, strip/keep, server group, auth method |
| NAS identity | NAS-Identifier, NAS-IP-Address, NAS-IPv6-Address |

Default behavior: try servers in priority order; on timeout, fail over; mark a server dead after N
consecutive failures (default 3) for a dead-time (default 30 s); probe with a lightweight request.

## 3. Authentication and authorization

Request attributes (minimum):

| Attribute | Source |
|---|---|
| User-Name | PPPoE/PAP/CHAP or DHCP identity |
| User-Password / CHAP-Password | Credentials (never logged) |
| NAS-Identifier, NAS-IP-Address | System config |
| NAS-Port, NAS-Port-Id | Access interface/VLAN |
| Calling-Station-Id | Client MAC |
| Framed-Protocol | PPP or IPoE |
| Service-Type | Framed/Outbound |
| Acct-Session-Id | Generated session ID |
| State | Opaque challenge state |
| Message-Authenticator | When required |

Response attributes interpreted:

| Attribute | Use |
|---|---|
| Framed-IP-Address / Framed-IPv6-Prefix | Address assignment |
| Framed-Pool / Framed-IPv6-Pool | Pool selection |
| Delegated-IPv6-Prefix | PD assignment |
| Session-Timeout | Absolute session limit |
| Idle-Timeout | Idle limit |
| Acct-Interim-Interval | Accounting cadence |
| Filter-Id | ACL/QoS profile reference |
| Class | Opaque, echoed in accounting |
| Vendor-Specific | QoS, NAT, PBA, walled garden (vendor ID registry) |
| Reply-Message | User-facing reason (sanitized) |

Unknown attributes are ignored unless `strict_attributes` is enabled, in which case the request is
rejected with a clear error.

## 4. Transaction state machine

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Sending: request queued
  Sending --> Waiting: packet sent
  Waiting --> Success: Accept/ACK
  Waiting --> Rejected: Reject/NAK
  Waiting --> Challenge: Access-Challenge
  Waiting --> Retry: timeout
  Retry --> Sending: attempts left
  Retry --> Failed: attempts exhausted
  Challenge --> Sending: response built
  Success --> [*]
  Rejected --> [*]
  Failed --> [*]
```

Each transaction has a 32-bit identifier, a cryptographic request authenticator, a deadline, and a
duplicate cache keyed by `(server, identifier, client)` to suppress replays.

## 5. Accounting

- Start on session activation; Stop on termination; Interim at `Acct-Interim-Interval`.
- Attributes: Acct-Status-Type, Acct-Session-Id, Acct-Session-Time, Acct-Input/Output-Octets,
  Acct-Input/Output-Packets, Acct-Terminate-Cause, Class, NAS-Identifier.
- Counters are read from the dataplane session entry, not from control-plane approximations.
- Accounting requests are queued durably; if the server is unavailable, records spool to disk and retry
  with exponential backoff. Forwarding is never blocked.
- Duplicate suppression: the same `(session_id, status, sequence)` is not sent twice unless a retry is
  required by timeout.

## 6. CoA and Disconnect-Message

```mermaid
sequenceDiagram
  participant RAD as RADIUS
  participant SUB as subscriber
  participant POL as policy
  participant DP as dataplane
  RAD->>SUB: CoA-Request (session-id, attributes)
  SUB->>SUB: authenticate request, correlate session
  SUB->>POL: resolve policy
  POL->>DP: stage/commit policy swap
  DP-->>POL: applied
  SUB-->>RAD: CoA-ACK
  Note over SUB,RAD: On failure, CoA-NAK with Error-Cause
```

- CoA listener binds to a configured management address and requires the shared secret and, optionally,
  mTLS.
- Supported changes: QoS, ACL, session/idle timeout, NAT policy, walled garden.
- Address changes are not supported via CoA in v1; they require re-authentication.
- DM terminates the session with `Acct-Terminate-Cause = Admin-Reset` or the requested cause.

## 7. Failure handling

| Failure | Behavior |
|---|---|
| Server timeout | Retry per policy, then fail over |
| All servers down | New auth fails with `VR-AAA-6001`; existing sessions continue; alarm |
| Shared secret mismatch | Request discarded, log, alarm; no retry storm |
| Malformed response | Discard, count, retry once, then fail |
| Duplicate response | Suppress by identifier/authenticator |
| Accounting server down | Spool to disk, retry, loss counter after spool limit |
| CoA from unknown source | Reject, audit, rate-limit |
| Clock skew | Use event time from local monotonic clock plus NTP offset; log skew |

## 8. Security

- Shared secrets stored encrypted at rest with a key from the system keystore.
- RADIUS over TLS (RFC 6614) supported for auth/acct where configured.
- Message-Authenticator required for Access-Request when configured.
- Source address validation for CoA/DM; shared secret plus optional mTLS.
- Request rate limits per server and per NAS.
- No password, CHAP secret, or shared secret in logs or telemetry.
- Replay protection using identifier and authenticator caches.

## 9. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `SubscriberService.GetRadiusServers` | gRPC | Status and counters |
| `SubscriberService.TestRadiusServer` | gRPC | Admin probe, audited |
| `aaa.radius.server.down/up` | Event | Alarm |
| `aaa.radius.auth.failure` | Event | Aggregated, no credentials |
| `aaa.radius.accounting.spooled` | Event | Backlog warning |

## 10. Counters

- requests sent, responses received, timeouts, retries, failures by reason;
- auth accept/reject/challenge;
- accounting start/interim/stop, spool depth, spool drops;
- CoA/DM received, ACK/NAK, processing latency;
- per-server RTT histogram and dead-time transitions.

## 11. Related documents

- `PPPOE.md`, `IPOE.md`, `DHCP.md`
- `../07-compliance/CGNAT_LOGGING.md`
- `../03-interfaces/protobuf/subscriber.proto`
- `../10-decisions/ADR-0007.md`

---

## 12. Filter-Id directional policy contract

RADIUS Filter-Id (Attribute 11) is a named subscriber profile selector. The profile registry maps it
to a bundle with explicit UP and DOWN QoS policy references and optional subscriber security policy.
Example: `FIBER-100M` -> `FIBER-100M-UP` (subscriber ingress/upload policing) and
`FIBER-100M-DOWN` (subscriber egress/download shaping and HQoS). It is not a free-form rate string.

The initial model requires one unambiguous authoritative Filter-Id per session. Missing, unknown,
duplicate or conflicting values follow explicit authentication policy; never silently assign unlimited
service. Resolve names to immutable handles at session activation. CoA stages both directions and
swaps one generation atomically; on failure retain old policy and NAK. See
`RADIUS_FILTER_ID_POLICY_MODEL.md` and `POLICY_PRECEDENCE.md`.
