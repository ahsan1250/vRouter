# API Catalog

> Document ID: VROUTER-IF-001 | Version: 0.1.2-draft | Status: Draft for review
> Phase: 2 | Last updated: 2026-12-05

## 1. Conventions

| Item | Convention |
|---|---|
| External base path | `/api/v1` |
| Internal transport | gRPC over Unix domain socket |
| External transport | HTTPS/TLS 1.3, HTTP/2; WebSocket for streams |
| IDs | UUIDv7 unless stated |
| Time | RFC 3339 UTC |
| Pagination | `cursor`, `limit` (max 1000) |
| Idempotency | `Idempotency-Key` header for POST/PUT |
| Errors | `application/problem+json` with `code` from the registry |
| Versioning | Path major; additive changes within a major |
| Rate limit | Per identity and endpoint; `429` with `Retry-After` |

## 2. Master API registry

| API ID | Method / RPC | Service | Auth | Audit | Rate limit |
|---|---|---|---|---|---|
| api.system.getVersion | GET /system/version | System | viewer | No | 60/min |
| api.system.getHealth | GET /system/health | System | viewer | No | 120/min |
| api.system.getResources | GET /system/resources | System | viewer | No | 60/min |
| api.system.listProcesses | GET /system/processes | System | viewer | No | 60/min |
| api.system.getHardware | GET /system/hardware | System | viewer | No | 30/min |
| api.system.getDataplaneStats | GET /system/dataplane/stats | System | viewer | No | 60/min |
| api.system.upgrade | POST /system/upgrade | System | admin | Yes | 1/min |
| api.interface.list | GET /interfaces | Interface | viewer | No | 120/min |
| api.interface.get | GET /interfaces/{name} | Interface | viewer | No | 120/min |
| api.interface.getCounters | GET /interfaces/{name}/counters | Interface | viewer | No | 120/min |
| api.routing.getIpv4Routes | GET /routing/ipv4/routes | Routing | viewer | No | 60/min |
| api.routing.getIpv6Routes | GET /routing/ipv6/routes | Routing | viewer | No | 60/min |
| api.routing.getBgpPeers | GET /routing/bgp/peers | Routing | viewer | No | 60/min |
| api.routing.resetBgpPeer | POST /routing/bgp/peers/{peer}/reset | Routing | operator | Yes | 6/min |
| api.routing.getOspfNeighbors | GET /routing/ospf/neighbors | Routing | viewer | No | 60/min |
| api.routing.getIsisNeighbors | GET /routing/isis/neighbors | Routing | viewer | No | 60/min |
| api.routing.listVrfs | GET /routing/vrfs | Routing | viewer | No | 60/min |
| api.subscriber.list | GET /subscribers | Subscriber | viewer | No | 60/min |
| api.subscriber.listSessions | GET /subscribers/sessions | Subscriber | viewer | No | 60/min |
| api.subscriber.get | GET /subscribers/{id} | Subscriber | viewer | No | 120/min |
| api.subscriber.disconnect | POST /subscribers/{id}/disconnect | Subscriber | operator | Yes | 60/min |
| api.subscriber.getSummary | GET /subscribers/summary | Subscriber | viewer | No | 60/min |
| api.subscriber.getPppoeStats | GET /subscribers/pppoe/stats | Subscriber | viewer | No | 60/min |
| api.subscriber.getIpoeStats | GET /subscribers/ipoe/stats | Subscriber | viewer | No | 60/min |
| api.subscriber.listPools | GET /subscribers/pools | Subscriber | viewer | No | 60/min |
| api.aaa.radiusGroups.list | GET /aaa/radius-groups | Subscriber/AAA | viewer | No | 60/min |
| api.aaa.radiusGroups.get | GET /aaa/radius-groups/{name} | Subscriber/AAA | viewer | No | 120/min |
| api.aaa.radiusGroups.create | POST /aaa/radius-groups (expected_generation) | Subscriber/AAA | engineer | Yes | 10/min |
| api.aaa.radiusGroups.update | PUT /aaa/radius-groups/{name} (expected_generation) | Subscriber/AAA | engineer | Yes | 10/min |
| api.aaa.radiusGroups.delete | DELETE /aaa/radius-groups/{name}?expected_generation=... | Subscriber/AAA | engineer | Yes | 10/min |
| api.aaa.radiusGroups.test | POST /aaa/radius-groups/{name}/test | Subscriber/AAA | engineer | Yes | 6/min |
| api.nat.listTranslations | GET /nat/translations | NAT | viewer | No | 60/min |
| api.nat.getCgnatBindings | GET /nat/cgnat/bindings | NAT | viewer | No | 60/min |
| api.nat.getCgnatStats | GET /nat/cgnat/stats | NAT | viewer | No | 60/min |
| api.nat.listStaticMappings | GET /nat/static | NAT | viewer | No | 60/min |
| api.nat.createStaticMapping | POST /nat/static | NAT | engineer | Yes | 10/min |
| api.qos.listPolicies | GET /qos/policies | QoS | viewer | No | 60/min |
| api.qos.getInterfaceStats | GET /qos/interfaces/{name} | QoS | viewer | No | 60/min |
| api.acl.listPolicies | GET /acl/policies | ACL | viewer | No | 60/min |
| api.config.getCandidate | GET /config/candidate | Config | engineer | No | 60/min |
| api.config.applyCandidate | PUT /config/candidate | Config | engineer | Yes | 30/min |
| api.config.validate | POST /config/validate | Config | engineer | No | 30/min |
| api.config.commit | POST /config/commit | Config | engineer | Yes | 10/min |
| api.config.rollback | POST /config/rollback | Config | engineer | Yes | 10/min |
| api.config.getRunning | GET /config/running | Config | viewer | No | 60/min |
| api.config.getStartup | GET /config/startup | Config | viewer | No | 60/min |
| api.auth.login | POST /auth/login | API | public | Yes | 10/min |
| api.auth.refresh | POST /auth/refresh | API | session | No | 60/min |
| api.auth.listUsers | GET /auth/users | API | admin | No | 30/min |
| api.auth.listRoles | GET /auth/roles | API | admin | No | 30/min |
| api.telemetry.stream | WS /telemetry/stream | Telemetry | viewer | No | 5 conns |
| api.events.stream | WS /events/stream | Telemetry | viewer | No | 5 conns |
| api.logs.query | GET /logs | System | viewer | Yes | 30/min |
| api.audit.query | GET /audit/records | Audit | auditor | Yes | 30/min |
| api.audit.verify | POST /audit/verify | Audit | auditor | Yes | 10/min |
| api.compliance.query | POST /compliance/query | Audit | compliance | Yes | 10/min |
| api.compliance.export | POST /compliance/export | Audit | compliance | Yes | 2/min |
| api.diagnostics.ping | POST /diagnostics/ping | System | operator | Yes | 10/min |
| api.diagnostics.traceroute | POST /diagnostics/traceroute | System | operator | Yes | 10/min |
| api.diagnostics.packetTrace | POST /diagnostics/packet-trace | System | admin | Yes | 2/min |

### Subscriber session listing

`GET /subscribers/sessions` (`api.subscriber.listSessions`) is the session-record view used by
`show subscriber session`. It accepts `type` (`pppoe`/`ipoe`), `interface`, `vlan`, `qinq_outer_vlan`,
`qinq_inner_vlan`, `radius_group` (pinned group name), `state`, `username`, `ip`, `client_mac` and
`dual_stack` filters, with the standard `cursor`/`limit` pagination. Only `dual_stack=true` is
supported as a filter; `false` and omission both mean any session. The literal path is declared
before `/subscribers/{id}`; OpenAPI matching prefers the literal segment, so session detail is not
shadowed.
`GET /subscribers` remains the general subscriber list and keeps its existing filters.

### Hardware capability response

`GET /system/hardware` returns the versioned `vrouter.hwcaps/v1` snapshot. It includes the
support-matrix identity/digest, discovery timestamp and generation, adapter PCI identity, exact SKU
when known, PCIe maximum and negotiated link, driver/firmware/DPDK/VPP tuple, typed platform/CPU/socket/NUMA/memory/storage topology and per-port
link/queue/RSS/FEC/offload observations. Advertised, observed and qualified capabilities remain distinct.
The Rust hardware service is the single authority for support status; REST and gRPC must not
recalculate it independently. The snapshot is read-only. Administrative rescan is a CLI/control
operation with audit and rate limiting, not an unauthenticated REST write.

## 3. Internal API registry

| API ID | RPC | Producer | Consumer | Auth |
|---|---|---|---|---|
| api.internal.system.getHardware | SystemService.GetHardware | vrouter-hwprobe | vrouter-api / CLI | UDS peer |
| api.internal.config.validate | ConfigService.Validate | Config | managers | UDS peer |
| api.internal.config.commit | ConfigService.Commit | Config | managers | UDS peer |
| api.internal.dp.stage | DataplaneService.Stage | managers | dp-agent | UDS peer |
| api.internal.dp.apply | DataplaneService.Apply | managers | dp-agent | UDS peer |
| api.internal.dp.reconcile | DataplaneService.Reconcile | managers | dp-agent | UDS peer |
| api.internal.sub.install | SubscriberService.InstallSession | subscriber | dp-agent | UDS peer |
| api.internal.aaa.radiusGroups | RadiusGroupService.List/Get/Create/Update/Delete/TestEndpoint | subscriber | API gateway / config clients | UDS peer |
| api.internal.rt.install | RoutingService.InstallRoute | routing | dp-agent | UDS peer |
| api.internal.nat.install | NatService.InstallBinding | policy | dp-agent | UDS peer |
| api.internal.qos.install | QosService.InstallHierarchy | policy | dp-agent | UDS peer |
| api.internal.telemetry.read | TelemetryService.ReadCounters | telemetry | dp-agent | UDS peer |
| api.internal.event.publish | EventService.Publish | all | telemetry | UDS peer |

## 4. Error and rate-limit behavior

- `400` validation, `401` unauthenticated, `403` forbidden, `404` not found, `409` conflict,
  `429` rate limited, `503` dependency unavailable, `504` timeout.
- Every error body includes `code`, `message`, `details`, `trace_id`.
- Rate limits are token-bucket per identity; bursts are bounded.
- Long-running operations return `202` with an operation ID; poll `/operations/{id}`.

## 5. Related documents

- `SERVICE_CONTRACTS.md`, `INTERNAL_APIS.md`, `EVENT_CATALOG.md`
- `REST_API_SPECIFICATION.md`, `GRPC_SPECIFICATION.md`, `ERROR_CODE_REGISTRY.md`
- `openapi/vrouter-v1.yaml`, `protobuf/`


## RADIUS group contract

The six `api.aaa.radiusGroups.*` operations are registered in the master API registry above.
Their normative schemas are in `openapi/vrouter-v1.yaml` and `protobuf/aaa.proto`; the canonical
steering and validation behavior is in `../02-subsystems/RADIUS_GROUP_STEERING.md`.
