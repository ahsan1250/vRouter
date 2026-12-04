# RADIUS Group Steering

> Document ID: VROUTER-SS-AAA-002 | Version: 0.2.0-draft | Status: Project-owner-approved v1 design baseline; implementation pending
> Last updated: 2026-12-04

## 1. Purpose and terminology

vRouter supports multiple independent named RADIUS groups so subscribers arriving on different access VLANs can be authenticated and accounted against the correct AAA endpoints.

The operator creates objects named `group1`, `group2`, etc. **The group itself is the complete steering object.** It contains its Authentication server IP/port, Accounting server IP/port, security references, transaction parameters, and one or more VLAN match definitions. There is no separate RADIUS domain object and no required indirection through separate auth/account server-group objects in this initial model.

A RADIUS group is not a tenant, VRF, username realm, routing domain, subscriber profile or QoS namespace.

## 2. Group data model

| Attribute | Required | Description |
|---|---|---|
| `name` | Yes | Unique operator-defined name such as `group1` |
| `authentication.address` | Yes | Auth server IPv4/IPv6 literal address; DNS names are not accepted in v1 |
| `authentication.port` | Yes | Auth destination port; default 1812/UDP |
| `authentication.secret_ref` or `tls_profile` | Yes | Secure reference for endpoint authentication |
| `accounting.address` | Yes | Accounting server IPv4/IPv6 literal address; DNS names are not accepted in v1 |
| `accounting.port` | Yes | Accounting destination port; default 1813/UDP |
| `accounting.secret_ref` or `tls_profile` | Yes | Secure reference for accounting endpoint |
| `vlan_matches[]` | Yes, one or more | Access attachment and VLAN tag selector(s) |
| `authentication.timeout/retries` | Yes, defaults allowed | Bounded auth transaction behavior |
| `accounting.timeout/retry_policy` | Yes, defaults allowed | Accounting retry and spool behavior |

Authentication and accounting endpoints are independently configured. They can be different IPs, ports, hosts and security profiles. A group may initially have one auth endpoint and one accounting endpoint. Multi-server redundancy within a group is not implied by this baseline and requires a separately specified extension.

## 3. VLAN match definitions

Every VLAN match is scoped to an access interface or logical attachment to avoid collisions where different POPs reuse VLAN IDs.

### 3.1 802.1Q single-tag match

Match key: `(access_attachment, vlan_id)`.

Example: interface `TenGigabitEthernet0/1`, VLANs `100-110` -> `group1`.

### 3.2 QinQ double-tag match

Match key: `(access_attachment, outer_s_vlan, inner_c_vlan)`.

Example: interface `TenGigabitEthernet0/2`, outer S-VLAN `200`, inner C-VLANs `10-30` -> `group1`.

Outer-only or inner-only wildcard matching is permitted only if explicitly configured and validated. Exact tuple matches outrank explicit wildcard matches. Equal-specificity overlaps that could resolve to different groups are invalid.

### 3.3 Validation rules

- VLAN IDs must be valid for the configured tag protocol and tag depth.
- The attachment/interface is part of every match key; identical VLAN IDs on different attachments may map to different groups.
- A given ingress tag stack must resolve to at most one group.
- Overlapping ranges, wildcard collisions and ambiguous single-tag/QinQ matches are rejected during candidate configuration validation/commit.
- Untagged access requires an explicit untagged selector if the product supports it; there is no implicit default group.
- A missing match returns a typed `NO_RADIUS_GROUP_MATCH` failure; no silent global/default RADIUS endpoint is used.
- The resolver consumes trusted ingress metadata. User-supplied RADIUS attributes cannot choose or override the group.

## 4. Session admission and request routing

1. PPPoE or IPoE access processing identifies the logical attachment and received VLAN stack.
2. The Rust Subscriber Manager invokes the RADIUS Group Resolver.
3. Exactly one group is selected. No match or ambiguity blocks new authentication and emits an operational event.
4. Access-Request and Access-Challenge exchanges use the selected group's authentication address/port.
5. Access-Reject is authoritative; it does not cause an attempt against another group.
6. On Access-Accept, the session stores the group name/ID, configuration generation, auth endpoint identity and accounting endpoint identity.
7. Accounting Start, Interim and Stop use the accounting endpoint pinned to that session. A later VLAN/group config change affects new sessions only; it does not silently move existing sessions.

## 5. Accounting durability and CoA

Accounting is asynchronous and must never block forwarding. When the endpoint is unavailable, events are persisted in the mandatory local WAL/spool and retried with bounded backoff. Event identity and Acct-Session-Id remain stable across retries. Delivery is at-least-once; duplicate behavior is explicit and tested.

CoA/Disconnect uses the standard RADIUS CoA listener on UDP/3799. In v1, the only authorized
source for a group is that group's configured authentication endpoint IP, authenticated with the
same `authentication.secret_ref` (or its configured TLS profile where the transport supports it).
The accounting endpoint is not implicitly trusted as a CoA source. A request is accepted only when
the source address matches the session's pinned group's authentication endpoint and the request
correlates to a session pinned to that same group. The source UDP port is not an identity key.
A separate CoA source address, wildcard client or cross-group CoA authority is not supported in v1.
Invalid source, secret or group/session correlation is rejected and audited. The session's pinned
group remains the source of truth for outbound accounting.

## 6. Global QoS/HQoS integration

All RADIUS groups share one global Filter-Id namespace and global QoS/HQoS profile registry. A Filter-Id has one canonical meaning independent of which group authenticated the subscriber. UP and DOWN policy objects are resolved by the global registry. Group-specific redefinition of a Filter-Id is prohibited. Optional per-group allow-lists may restrict which global profiles a group is permitted to return, but cannot alter profile semantics.

## 7. Example configuration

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
```

The CLI grammar in `../03-interfaces/CLI_SPECIFICATION.md` is the v1 design baseline and is aligned with the REST/gRPC contracts. Secrets must be stored through secure references and never displayed.

## 8. Control-plane and dataplane boundary

The entire resolver, config validation, RADIUS transaction engine, session pinning, accounting spool and CoA authorization are Rust control-plane responsibilities. The C/C++ VPP/DPDK dataplane only receives the resolved subscriber/session policy handles. No RADIUS network I/O, group lookup, string matching, SQL access or config traversal occurs per packet.

## 9. Required operational telemetry

Per group and per endpoint: auth attempts, accepts, rejects, challenges, timeouts, retries, RTT, accounting queue depth, WAL/spool bytes, oldest pending record age, delivery failures, CoA/Disconnect counts, and group-match/no-match/ambiguity counters. Secrets are never included in logs, metrics labels or CLI output.

## 10. v1 design decisions and implementation boundary

The project owner approved this v1 design baseline on 2026-12-04. The contract is intentionally constrained:

- Exactly one authentication endpoint and one accounting endpoint per group; multiple ordered endpoints and implicit failover are excluded.
- Endpoint addresses are IPv4/IPv6 literals only; DNS names are excluded.
- The CLI grammar, REST resources and gRPC messages are frozen as the v1 design contract and must remain semantically aligned.
- CoA/Disconnect on UDP/3799 is authorized only from the pinned group's authentication endpoint IP using its authentication security reference; the accounting endpoint is not implicitly trusted.
- Group selection, candidate validation, session pinning and accounting endpoint selection are Rust control-plane responsibilities; the C/C++ dataplane receives only resolved handles.
- The formal OpenAPI/protobuf parser, compiler and compatibility results are tracked separately in `../12-validation/DOCUMENTATION_VALIDATION.md`.

This approval closes the Q-40 design decision only. It does not authorize source-code implementation, generated stubs or a runtime capability claim.