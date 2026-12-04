# RADIUS Subsystem

> Document ID: VROUTER-SS-AAA-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Scope

RADIUS client functionality for authentication, authorization, accounting, Change of Authorization
(CoA), and Disconnect-Message (DM). Supported standards: RFC 2865, 2866, 2868, 2869, 3579, 5176.

The vRouter does not implement a RADIUS server in v1.

## 2. Named RADIUS group model

The operator-facing object is a named group such as `group1` or `group2`. Each group directly
contains one authentication endpoint (IP + port), one accounting endpoint (IP + port), secure
credential/TLS references, transaction parameters, and one or more access VLAN match entries.
There is no separate realm-to-server-group or domain-to-server-group layer in this model.

| Object | Attributes |
|---|---|
| Named RADIUS group | name; auth address/port; accounting address/port; separate secret/TLS references; timeout/retry settings; VLAN match list |
| 802.1Q VLAN match | access interface/attachment + single VLAN ID or range |
| QinQ VLAN match | access interface/attachment + outer S-VLAN + inner C-VLAN or explicitly configured ranges/wildcards |
| NAS identity | NAS-Identifier, NAS-IP-Address, NAS-IPv6-Address |

Authentication and accounting endpoints are independently configured and may use different server
addresses and ports. The baseline group has one auth endpoint and one accounting endpoint; multiple
ordered endpoints within one group are not implied and require a separately approved extension.

Group selection is performed before Access-Request using trusted ingress attachment and parsed VLAN
tags. Exactly one group must match. Overlapping or ambiguous VLAN matches are rejected at commit;
missing matches fail new authentication closed. Existing sessions retain their selected group for
accounting continuity. Full matching and lifecycle rules are defined in
`RADIUS_GROUP_STEERING.md`.

Because the baseline group has one endpoint per function, endpoint priority/dead-server failover
does not select a different group. Authentication timeout/retry exhaustion fails new authentication;
Access-Reject is authoritative. Accounting records are durably spooled and retried if the configured
accounting endpoint is unavailable.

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


## 10. Named RADIUS groups and VLAN steering (proposed design baseline)

The operator-facing object is a **named RADIUS group**, for example `group1` or `group2`. The group name is the configuration identity. It directly contains:

- Authentication server IP address and authentication port (normally UDP/1812).
- Accounting server IP address and accounting port (normally UDP/1813).
- One or more access VLAN match definitions: untagged/802.1Q where applicable, or QinQ outer S-tag and inner C-tag matching.
- Shared secret / TLS security profile and transaction parameters for each configured endpoint.

There is no separate operator-created RADIUS domain object, realm object, or mandatory server-group indirection in this model. A group is not a VRF, tenant, username realm, or QoS namespace. If a deployment later needs multiple redundant servers per function, that is an explicit extension to the group schema; it must not be implied by the initial single-endpoint contract.

### 10.1 Group configuration model

| Field | Meaning |
|---|---|
| `name` | Unique operator-defined group name, e.g. `group1` |
| `auth.address` | Authentication RADIUS server IPv4/IPv6 address or resolvable host |
| `auth.port` | Authentication destination port; default 1812/UDP |
| `auth.secret_ref` / `auth.tls_profile` | Secret-manager reference or configured RADIUS/TLS security profile; never expose secret in show output |
| `accounting.address` | Accounting RADIUS server IPv4/IPv6 address or resolvable host |
| `accounting.port` | Accounting destination port; default 1813/UDP |
| `accounting.secret_ref` / `accounting.tls_profile` | Accounting endpoint security settings |
| `vlan_match[]` | One or more access attachment and VLAN-tag match entries |
| `timeout`, `retries`, `dead_time` | Bounded transaction behavior, separately configurable for auth and accounting |

### 10.2 VLAN match model

Each VLAN match is evaluated against trusted ingress metadata from the access interface/attachment:

- 802.1Q: attachment/interface + VLAN ID (single tag).
- QinQ: attachment/interface + outer S-VLAN + inner C-VLAN. The match may specify both tags; outer-only or inner-only wildcard matching is permitted only when explicitly configured.
- VLAN ranges may be configured for 802.1Q IDs and for QinQ outer/inner fields where the CLI/API schema supports ranges.
- The same VLAN ID may be reused on different access interfaces/attachments.
- Within the same attachment and tag depth, overlapping matches that could select different groups are a commit-time validation error.
- More-specific exact QinQ tuple matches take precedence over an explicitly configured wildcard; equal-specificity ambiguity is rejected.
- Untagged traffic has no implicit group. It requires an explicit untagged match if supported by the access service.

Example: `group1` can match 802.1Q VLANs 100-110 on access interface `TenGigabitEthernet0/1` and QinQ outer VLAN 200, inner VLANs 10-30 on `TenGigabitEthernet0/2`. `group2` can match another set of VLANs and endpoints.

### 10.3 Selection and session pinning

1. PPPoE or IPoE ingress processing supplies the access interface and parsed VLAN stack to the Rust Subscriber Manager.
2. The RADIUS Group Resolver selects exactly one configured group before the first Access-Request.
3. Authentication requests use that group's auth address and port. Access-Reject is authoritative and does not trigger trying another group's server.
4. On Access-Accept, the session stores the selected group name/config generation and the auth/accounting endpoint identities.
5. Accounting Start, Interim and Stop are sent to the accounting endpoint of the same selected group, even if the subscriber's VLAN configuration later changes. Existing sessions are not silently re-steered.
6. CoA/Disconnect is accepted only from an authorized RADIUS client identity and correlated to the existing session; the session's group association is retained for outbound accounting and audit.
7. If no VLAN match exists, or the match is ambiguous, authentication fails closed with a specific operational reason. No global/default endpoint is silently selected.

### 10.4 Authentication vs accounting failure semantics

- Authentication timeout/unreachable follows configured bounded retries for that group's auth endpoint; after exhaustion, new authentication fails. An Access-Reject is not a transport failure and must not fail over.
- Accounting is asynchronous and durable: queue locally, spool to the mandatory WAL when unavailable, retry with bounded backoff, and never block packet forwarding.
- Accounting records retain stable Acct-Session-Id and event identity across retries. Delivery is at-least-once; receiver-side duplicate handling must be documented and tested.
- Authentication and accounting addresses/ports may be different. Their secrets/TLS profiles and timeouts are configured independently.
- Auth and accounting health, latency, timeout, retry, reject, queue depth, spool bytes and delivery lag are observable per group and endpoint.

### 10.5 Shared QoS/HQoS policy namespace

RADIUS groups select where AAA requests go; they do not own or duplicate QoS/HQoS profiles. All groups use the same global Filter-Id namespace and global QoS/HQoS profile registry. An Access-Accept from any group containing the same Filter-Id resolves to the same canonical profile and directional UP/DOWN policy. A domain/group-specific meaning for the same Filter-Id is prohibited. Profile authorization allow-lists may be added separately, but cannot change the canonical profile meaning.

### 10.6 Illustrative CLI (syntax proposal, not frozen)

```text
aaa radius group group1
  authentication-server 10.10.10.10 port 1812
  authentication-secret SECRET-REF-AUTH-1
  accounting-server 10.10.10.11 port 1813
  accounting-secret SECRET-REF-ACCT-1
  vlan 100-110 interface TenGigabitEthernet0/1
  qinq outer-vlan 200 inner-vlan 10-30 interface TenGigabitEthernet0/2
!
aaa radius group group2
  authentication-server 10.20.20.10 port 1812
  accounting-server 10.20.20.11 port 1813
  vlan 300-399 interface TenGigabitEthernet0/3
!
show aaa radius groups
show aaa radius group group1
show aaa radius group group1 vlan-matches
test aaa radius group group1 authentication
test aaa radius group group1 accounting
```

These commands illustrate the data model only. Final grammar, API schema, error codes and protocol contracts must be versioned together before implementation.
