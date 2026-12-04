# REST API Specification

> Document ID: VROUTER-IF-006 | Version: 0.1.2-draft | Status: Draft for review
> Phase: 2 | Last updated: 2026-12-05

The normative machine-readable contract is `openapi/vrouter-v1.yaml`. This document explains the
conventions and the endpoint groups.

## 1. Base and versioning

- Base URL: `https://<appliance>/api/v1`
- Major version in path; additive changes within v1.
- Deprecation via `Sunset` and `Deprecation` headers, one minor release overlap.
- Content type: `application/json`; errors `application/problem+json`.

## 2. Authentication

| Method | Use |
|---|---|
| OIDC Authorization Code + PKCE | Web UI |
| OAuth2 client credentials | Service integrations |
| mTLS | Machine-to-machine |
| Session cookie | Web UI after login |

Bearer tokens are short-lived (15 min) with refresh (8 h). Failed auth returns `401` with
`WWW-Authenticate`. Authorization is enforced per endpoint and per object.

## 3. Common parameters

| Parameter | Type | Notes |
|---|---|---|
| `cursor` | string | Opaque pagination cursor |
| `limit` | int | 1-1000, default 100 |
| `sort` | string | Field name, `-` prefix for desc |
| `filter` | string | Field filters, documented per endpoint |
| `fields` | string | Sparse fieldsets |
| `Idempotency-Key` | header | Required for POST/PUT that mutate |

## 4. Endpoint groups

### System

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/system/version` | - | `{version, build, vpp, dpdk, uptime_s}` |
| GET | `/system/health` | - | `{status, services[], alarms[]}` |
| GET | `/system/resources` | - | `{cpu[], memory, disk[], hugepages}` |
| GET | `/system/processes` | - | `{processes[]}` |
| GET | `/system/hardware` | - | `{cpu, memory, nics[], storage[], support_status}` |
| GET | `/system/dataplane/stats` | - | `{nodes[], interfaces[], drops[]}` |
| POST | `/system/upgrade` | `{image_url, checksum}` | `202 {operation_id}` |

### Interfaces

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/interfaces` | filters | `{items[], cursor}` |
| GET | `/interfaces/{name}` | - | `{name, state, mtu, addresses[], vlan, counters}` |
| GET | `/interfaces/{name}/counters` | `interval` | `{rx, tx, drops, errors, series[]}` |

### Routing

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/routing/ipv4/routes` | `vrf`, `prefix` | `{items[], cursor}` |
| GET | `/routing/ipv6/routes` | `vrf`, `prefix` | `{items[], cursor}` |
| GET | `/routing/bgp/peers` | - | `{items[]}` |
| POST | `/routing/bgp/peers/{peer}/reset` | `{reason}` | `202 {operation_id}` |
| GET | `/routing/ospf/neighbors` | `vrf` | `{items[]}` |
| GET | `/routing/isis/neighbors` | `vrf` | `{items[]}` |
| GET | `/routing/vrfs` | - | `{items[]}` |

### Subscribers

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/subscribers` | `state`, `interface`, `username` | `{items[], cursor, summary}` |
| GET | `/subscribers/sessions` | `type`, `interface`, `vlan`, `qinq_outer_vlan`, `qinq_inner_vlan`, `radius_group`, `state`, `username`, `ip`, `client_mac`, `dual_stack`, `cursor`, `limit` | `{items[], cursor, summary}` |
| GET | `/subscribers/{id}` | - | `{session, accounting, policy, counters}` |
| POST | `/subscribers/{id}/disconnect` | `{reason}` | `202 {operation_id}` |
| GET | `/subscribers/summary` | - | `{total, pppoe, ipoe, dual_stack, rates}` |
| GET | `/subscribers/pppoe/stats` | `interface` | `{discovery, auth, sessions}` |
| GET | `/subscribers/ipoe/stats` | `interface` | `{dhcp, leases, pd}` |
| GET | `/subscribers/pools` | - | `{items[], utilization}` |

`/subscribers/sessions` is the session-record view used by `show subscriber session`. `type` accepts
`pppoe` or `ipoe`; `vlan` selects 802.1Q access; `qinq_outer_vlan`/`qinq_inner_vlan` select QinQ
access; `radius_group` matches the pinned group name; `ip` matches an IPv4 or IPv6 subscriber
address. The literal path is declared before `/subscribers/{id}` and is not shadowed by it.

REST query names map to the gRPC `ListSessions` request as follows:

| REST query | Proto field | Type | Values / semantics |
|---|---|---|---|
| `type` | `access_type` | `string` | `pppoe` or `ipoe`; omitted means any |
| `dual_stack` | `dual_stack` | `bool` | `true`: dual-stack only; `false` or omitted: any. Only `true` is supported as a filter. |
| `vlan` | `vlan` | `uint32` | 802.1Q access VLAN |
| `qinq_outer_vlan` | `qinq_outer_vlan` | `uint32` | QinQ outer S-VLAN |
| `qinq_inner_vlan` | `qinq_inner_vlan` | `uint32` | QinQ inner C-VLAN |
| `radius_group` | `radius_group` | `string` | Pinned RADIUS group name |
| `client_mac` | `client_mac` | `string` | Client MAC address |

Only `dual_stack=true` is supported as a filter. `false` and an omitted parameter both mean any
session; there is no single-stack-only request in v1. The proto field remains a plain `bool` because
changing it to `optional bool` would fail `buf breaking` against the change base.

### AAA / RADIUS groups

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/aaa/radius-groups` | `cursor`, `limit` | `{items[], cursor}` |
| POST | `/aaa/radius-groups` | `{name, authentication, accounting, authentication_settings, accounting_settings, vlan_matches[], expected_generation}` | `201 {group}` |
| GET | `/aaa/radius-groups/{name}` | - | `{group}` |
| PUT | `/aaa/radius-groups/{name}` | full group replacement plus `expected_generation` | `{group}` |
| DELETE | `/aaa/radius-groups/{name}` | `expected_generation` | `204`; rejected with `409` while active sessions reference the group |
| POST | `/aaa/radius-groups/{name}/test` | `{endpoint: authentication|accounting}` | `{reachable, latency_ms, result_code}` |

A group directly owns one auth endpoint and one accounting endpoint. Endpoint addresses are IPv4/IPv6 literals only in v1; DNS names are rejected. CoA/Disconnect on UDP/3799 is accepted only from the pinned group's authentication endpoint IP and its configured authentication security reference; the accounting endpoint is not implicitly trusted. VLAN matches are scoped to
`access_attachment`; 802.1Q uses a VLAN ID or range, while QinQ uses outer S-VLAN and inner C-VLAN
selectors. Explicit wildcard selectors are supported only where configured. Conflicting matches
are rejected by candidate validation. Secret material is never accepted or returned; APIs use
secret-manager references or approved TLS profile references. Group edits affect new sessions;
existing sessions retain their pinned group for accounting.

### NAT

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/nat/translations` | `vrf`, `inside`, `outside` | `{items[], cursor}` |
| GET | `/nat/cgnat/bindings` | `subscriber`, `outside` | `{items[]}` |
| GET | `/nat/cgnat/stats` | - | `{pools[], utilization, exhausted}` |
| GET | `/nat/static` | `vrf` | `{items[]}` |
| POST | `/nat/static` | `{name, mode, inside, outside, port_range}` | `201 {mapping}` |

### QoS and ACL

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/qos/policies` | - | `{items[]}` |
| GET | `/qos/interfaces/{name}` | - | `{policy, queues[], drops}` |
| GET | `/acl/policies` | - | `{items[]}` |
| GET | `/acl/policies/{name}/stats` | - | `{entries[]}` |

### Config

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/config/candidate` | - | `{generation, config}` |
| PUT | `/config/candidate` | `{config, base_generation}` | `{generation, diff}` |
| POST | `/config/validate` | - | `{valid, errors[]}` |
| POST | `/config/commit` | `{message, confirmed_minutes?}` | `{generation, results[]}` |
| POST | `/config/rollback` | `{generation}` | `{generation}` |
| GET | `/config/running` | - | `{generation, config}` |
| GET | `/config/startup` | - | `{generation, config}` |

### Auth and audit

| Method | Path | Request | Response |
|---|---|---|---|
| POST | `/auth/login` | `{username, password, mfa?}` | `{token, refresh, expires_in}` |
| POST | `/auth/refresh` | `{refresh}` | `{token, expires_in}` |
| GET | `/auth/users` | - | `{items[]}` |
| GET | `/auth/roles` | - | `{items[]}` |
| GET | `/logs` | `level`, `since` | `{items[], cursor}` |
| GET | `/audit/records` | `actor`, `action`, `since` | `{items[], cursor}` |
| POST | `/audit/verify` | `{from, to}` | `{valid, broken_at?}` |
| POST | `/compliance/query` | `{subject, ip, outside_ip, port, from, to}` | `{items[], cursor}` |
| POST | `/compliance/export` | `{query, format}` | `202 {operation_id}` |

### Diagnostics

| Method | Path | Request | Response |
|---|---|---|---|
| POST | `/diagnostics/ping` | `{target, count, size}` | `{results[]}` |
| POST | `/diagnostics/traceroute` | `{target, max_hops}` | `{hops[]}` |
| POST | `/diagnostics/packet-trace` | `{filter, duration_s}` | `202 {operation_id}` |

## 5. Streaming

| Endpoint | Protocol | Payload |
|---|---|---|
| `/telemetry/stream` | WebSocket | `{type, timestamp, metrics[]}` |
| `/events/stream` | WebSocket | event envelope |
| `/operations/{id}` | SSE/WebSocket | operation status |

Reconnect with `resume_token`; server sends a snapshot if the token is expired.

## 6. Status codes

| Code | Meaning |
|---|---|
| 200 | OK |
| 201 | Created |
| 202 | Accepted, operation in progress |
| 204 | No content |
| 400 | Validation error |
| 401 | Unauthenticated |
| 403 | Forbidden |
| 404 | Not found |
| 409 | Conflict (generation, duplicate) |
| 422 | Semantic validation error |
| 429 | Rate limited |
| 500 | Internal error |
| 503 | Dependency unavailable |
| 504 | Timeout |

## 7. Error example

```json
{
  "type": "https://docs.vrouter.example/errors/VR-SUB-3004",
  "title": "Duplicate session",
  "status": 409,
  "code": "VR-SUB-3004",
  "detail": "Session for username alice@isp already exists",
  "instance": "/api/v1/subscribers",
  "trace_id": "0192f3a4-...",
  "retryable": false
}
```

## 8. Rate limits

| Scope | Limit |
|---|---|
| Login | 10/min per IP |
| Read APIs | 120/min per user |
| Write APIs | 30/min per user |
| Export | 2/min per user |
| Streaming | 5 connections per user |

## 9. Related documents

- `API_CATALOG.md`, `ERROR_CODE_REGISTRY.md`
- `openapi/vrouter-v1.yaml`
- `../08-management/WEB_GUI_ARCHITECTURE.md`
