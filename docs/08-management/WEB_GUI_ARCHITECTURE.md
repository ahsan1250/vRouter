# Web GUI Architecture

> Document ID: VROUTER-MG-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Technology decision

- Backend: Rust (`axum`) behind `vrouter-api`, serving REST/OpenAPI and WebSocket.
- Frontend: React 18 + TypeScript + Vite, with a component library and charting layer.
- Rust/WASM for the frontend is **rejected for v1**: ecosystem maturity, accessibility tooling, hiring,
  and build complexity outweigh the benefits. This is recorded in ADR-0017 and may be revisited for
  performance-critical widgets.

## 2. Modules

| Module | Pages | Primary API |
|---|---|---|
| Dashboard | overview, alarms, health | `/system/health`, `/telemetry/stream` |
| System | resources, processes, hardware, upgrade | `/system/*` |
| Interfaces | list, detail, counters, graphs | `/interfaces/*` |
| Routing | IPv4/IPv6 RIB/FIB, BGP/OSPF/IS-IS | `/routing/*` |
| Subscribers | summary, sessions, PPPoE, IPoE | `/subscribers/*` |
| AAA | RADIUS servers, auth stats, CoA | `/aaa/*` |
| NAT | translations, pools, CGNAT, PBA | `/nat/*` |
| QoS | policies, interfaces, hierarchies | `/qos/*` |
| ACL | policies, attachments, counters | `/acl/*` |
| Logs | operational logs, audit | `/logs`, `/audit` |
| Compliance | queries, exports, retention | `/compliance/*` |
| Config | candidate, diff, commit, rollback | `/config/*` |
| Users/Roles | users, roles, sessions | `/auth/*` |
| Diagnostics | ping, traceroute, packet trace | `/diagnostics/*` |

## 3. Architecture

```mermaid
flowchart LR
  B[Browser SPA] -->|HTTPS/TLS| GW[vrouter-api]
  B -->|WebSocket| GW
  GW -->|gRPC/UDS| SVC[services]
  GW -->|OIDC| IDP[Identity provider]
  GW -->|metrics query| VM[VictoriaMetrics]
  GW -->|logs query| CH[ClickHouse]
```

- The SPA is static assets served by the API gateway with strict CSP.
- Authentication uses OIDC Authorization Code + PKCE; tokens are short-lived.
- Authorization is enforced server-side per request; the UI hides actions but never relies on hiding.
- WebSocket streams telemetry and events; reconnect uses a resume token.

## 4. Real-time data

| Data | Transport | Interval | Retention |
|---|---|---|---|
| Interface counters | WebSocket | 1-5 s | client-side ring |
| System health | WebSocket | 5 s | latest |
| Alarms/events | WebSocket | on change | 1,000 recent |
| Session counts | WebSocket | 5 s | latest |
| Logs | REST pagination | on demand | server retention |
| Config generation | WebSocket | on change | latest |

Charts render at most 1 point per second and downsample for long windows. The browser never receives
per-packet data.

## 5. Key UX requirements

- Read-only dashboard loads in <= 2 s on a 10 Mbps link.
- Every destructive action requires confirmation and shows the affected objects.
- Config diff is syntax-highlighted and shows added/removed/changed lines.
- Commit shows per-service progress and a clear success/failure result.
- Errors include the error code and a link to documentation.
- Tables support filter, sort, pagination, and CSV export (permission-controlled).
- Accessibility: WCAG 2.1 AA, keyboard navigation, focus states, color-independent status.
- No dark patterns; no auto-refresh that discards unsaved edits.

## 6. Security

- CSP with no inline scripts; SRI for assets.
- CSRF protection via same-site cookies or bearer tokens with origin checks.
- Tokens stored in memory or HttpOnly secure cookies, not localStorage.
- XSS prevention by framework escaping and no `dangerouslySetInnerHTML` without sanitization.
- Clickjacking protection via `frame-ancestors 'none'`.
- Session timeout and idle logout.
- Audit of login, export, and config actions.
- No secrets in frontend bundles.

## 7. API usage

- OpenAPI-generated TypeScript client; contract tests in CI.
- Pagination with cursor tokens; no unbounded queries.
- Rate limits per user; 429 with `Retry-After`.
- Optimistic UI only for non-destructive actions; config changes wait for server confirmation.
- Idempotency keys for commit and export requests.

## 8. Failure handling

| Failure | UI behavior |
|---|---|
| API unreachable | Banner, retry with backoff, cached last-known data labeled stale |
| Auth expired | Redirect to login, preserve unsaved candidate in memory |
| Commit failed | Show per-service error, keep candidate |
| WebSocket lost | Reconnect, resync snapshot, mark gap |
| Slow query | Cancel button, server timeout, no spinner forever |
| Version mismatch | Warn and require reload |

## 9. Deployment

- Static assets bundled into the appliance image and served by the API.
- No CDN dependency in the data path; optional external CDN only for public docs.
- Content hashing for cache busting; `index.html` no-cache.
- Health endpoint for the UI (`/ui/health`) checks API readiness.

## 10. Related documents

- `CLI_ARCHITECTURE.md`, `TELEMETRY.md`
- `../03-interfaces/REST_API_SPECIFICATION.md`
- `../10-decisions/ADR-0017.md`
