# Service Contracts

> Document ID: VROUTER-IF-002 | Version: 0.1.1-draft | Status: Draft for review
> Phase: 2 | Last updated: 2026-12-05

Each service has one owner, one authoritative state set, and explicit contracts. A service may read
another service's state only through its API, never through its database or memory.

## 1. Config Service

| Field | Value |
|---|---|
| Service ID | `svc.config` |
| Process | `vrouter-config` |
| Owns | Candidate, running, startup config; commit journal; audit records |
| Dependencies | PostgreSQL, manager validators, dp-agent (dry-run) |
| Public APIs | `api.config.*` |
| Internal APIs | `ConfigService.Validate`, `ConfigService.Prepare`, `ConfigService.Commit`, `ConfigService.Abort`, `ConfigService.GetGeneration` |
| Events published | `config.committed`, `config.rollback`, `config.validation.failed` |
| Events consumed | None |
| Health | `ready` when DB reachable and generation loaded |
| Metrics | commit duration, validation errors, candidate size, generation |

## 2. Routing Service

| Field | Value |
|---|---|
| Service ID | `svc.routing` |
| Process | `vrouter-routing` |
| Owns | RIB, FIB shadow, VRF, route policy, BGP/OSPF/IS-IS/BFD state |
| Dependencies | Config, dp-agent, peers, PostgreSQL (policy) |
| Public APIs | `api.routing.*` |
| Internal APIs | `RoutingService.Validate`, `InstallRoute`, `GetFib`, `Reconcile`, `GetGeneration` |
| Events published | `routing.route.changed`, `routing.converged`, `routing.bgp.*`, `routing.ospf.*`, `routing.isis.*`, `routing.bfd.*`, `routing.vrf.*` |
| Events consumed | `config.committed` |
| Health | `ready` when FIB generation equals RIB generation |
| Metrics | routes, peers, SPF duration, FIB programming errors |

## 3. Subscriber Service

| Field | Value |
|---|---|
| Service ID | `svc.subscriber` |
| Process | `vrouter-subscriber` |
| Owns | Sessions, PPPoE/IPoE state, leases, pools, named RADIUS groups and VLAN steering, RADIUS transactions, accounting spool |
| Dependencies | Config, RADIUS, DHCP, PostgreSQL, dp-agent |
| Public APIs | `api.subscriber.*` (including `api.subscriber.listSessions`), `api.aaa.radiusGroups.*` |
| Internal APIs | `SubscriberService.Validate`, `InstallSession`, `RemoveSession`, `RestoreSessions`, `GetGeneration`; `RadiusGroupService.List/Get/Create/Update/Delete/TestEndpoint` |
| Events published | `subscriber.session.*`, `subscriber.pppoe.*`, `subscriber.ipoe.*`, `subscriber.pool.*`, `aaa.radius.*` |
| Events consumed | `config.committed`, `routing.vrf.deleted` (guard) |
| Health | `ready` when pools loaded and checkpoint reconciled |
| Metrics | sessions, setup/teardown rate, auth failures, pool utilization |

### 3.1 RADIUS group service contract (same subscriber-service owner)

The gRPC surface is `RadiusGroupService` in `protobuf/aaa.proto`. It is hosted by the Rust `vrouter-subscriber` process; it is not a separate state owner. Create/update/delete modify candidate configuration and are subject to global candidate validation and commit. VLAN-match collisions are rejected before commit. Reads never return secret material.

## 4. Policy Service

| Field | Value |
|---|---|
| Service ID | `svc.policy` |
| Process | `vrouter-policy` |
| Owns | NAT/CGNAT/PBA/DET44/NET44 objects, QoS policies/hierarchies, ACL objects |
| Dependencies | Config, PostgreSQL, dp-agent |
| Public APIs | `api.nat.*`, `api.qos.*`, `api.acl.*` |
| Internal APIs | `PolicyService.Validate`, `InstallNat`, `InstallQos`, `InstallAcl`, `Reconcile` |
| Events published | `nat.mapping.*`, `nat.block.*`, `nat.exhausted`, `qos.policy.*`, `acl.*` |
| Events consumed | `config.committed`, `subscriber.session.*` |
| Health | `ready` when policy generation matches config |
| Metrics | NAT sessions, pool utilization, QoS queues, ACL entries |

## 5. Telemetry Service

| Field | Value |
|---|---|
| Service ID | `svc.telemetry` |
| Process | `vrouter-telemetry` |
| Owns | Counter cache, alarms, SNMP agent, health aggregation |
| Dependencies | dp-agent, services, VictoriaMetrics, SNMP managers |
| Public APIs | `api.system.*`, `api.telemetry.stream`, `api.events.stream` |
| Internal APIs | `TelemetryService.ReadCounters`, `PublishEvent`, `GetHealth` |
| Events published | `telemetry.*`, `system.health.*` |
| Events consumed | All domain events |
| Health | `ready` when counters flowing and backends reachable |
| Metrics | scrape duration, event rate, alarm count |

## 6. Log Service

| Field | Value |
|---|---|
| Service ID | `svc.log` |
| Process | `vrouter-log` |
| Owns | Compliance records, lookup index, spool, integrity chain |
| Dependencies | dp-agent (ring), broker abstraction, ClickHouse, PostgreSQL (anchors) |
| Public APIs | `api.audit.*`, `api.compliance.*` |
| Internal APIs | `LogService.Ingest`, `Query`, `Verify`, `Export` |
| Events published | `compliance.record.written`, `compliance.loss` |
| Events consumed | `subscriber.session.*`, `nat.*` |
| Health | `ready` when consumer lag within bound |
| Metrics | ingest rate, lag, loss, query latency |

## 7. API Gateway

| Field | Value |
|---|---|
| Service ID | `svc.api` |
| Process | `vrouter-api` |
| Owns | Authentication sessions, RBAC cache, rate limits |
| Dependencies | All services, OIDC provider, TLS keystore |
| Public APIs | All `/api/v1` endpoints, WebSocket |
| Internal APIs | None (consumer only) |
| Events published | `auth.login.*`, `auth.access.denied` |
| Events consumed | `config.committed` (cache invalidation) |
| Health | `ready` when critical services ready |
| Metrics | request rate, latency, 4xx/5xx, active sessions |

## 8. Dataplane Agent

| Field | Value |
|---|---|
| Service ID | `svc.dp-agent` |
| Process | `vrouter-dp` helper or sidecar |
| Owns | VPP binary API connection, transaction staging, reconciliation |
| Dependencies | VPP, managers |
| Public APIs | None |
| Internal APIs | `DataplaneService.Stage/Apply/Abort/Reconcile/Dump` |
| Events published | `dataplane.reconcile.*`, `dataplane.error` |
| Events consumed | None |
| Health | `ready` when VPP API connected and generation synced |
| Metrics | API latency, staged objects, apply failures |

## 9. Contract change policy

- Additive fields are allowed within a major version.
- Removing or renaming a field requires a new major version.
- Enums are open; consumers must tolerate unknown values.
- `buf breaking` and OpenAPI diff run in CI.
- Deprecation requires one minor release of overlap.

## 10. Related documents

- `API_CATALOG.md`, `INTERNAL_APIS.md`, `EVENT_CATALOG.md`
- `../01-architecture/CONTROL_PLANE_ARCHITECTURE.md`


## RADIUS group configuration ownership

`vrouter-subscriber` owns named RADIUS groups. Each group contains an auth endpoint (IP/port), an accounting endpoint (IP/port), security references, transaction settings and one or more access VLAN match entries. Match keys include access interface/attachment and either one 802.1Q VLAN or QinQ outer/inner VLAN tags. Group resolution is performed before Access-Request; selected group identity is persisted in session state and used for all accounting events. QoS/HQoS profile resolution remains global and independent.


## 11. Hardware Inventory Service

| Field | Value |
|---|---|
| Service ID | `svc.hwprobe` |
| Process | `vrouter-hwprobe` (host-preflight and VPP-runtime modes) |
| Owns | Host/PCI/CPU/NUMA inventory, signed NIC support-matrix verification, per-adapter/per-port qualification state and final hwcaps snapshot |
| Dependencies | Linux sysfs/netlink, signed support-matrix artifact, VPP binary API and read-only `vrouter-hwcap` plugin |
| Public APIs | `GET /system/hardware`, `SystemService.GetHardware` |
| Internal APIs | VPP binary API hardware capability dump; no direct NIC EAL ownership |
| Events published | `system.hardware.inventory.updated`, `system.hardware.inventory.stale`, `system.hardware.device.rejected` |
| Events consumed | VPP runtime lifecycle and device/link state notifications |
| Health | `ready` only when host preflight, runtime inventory and signed-matrix verification succeed; candidate/unvalidated NICs remain excluded |
| Metrics | scan duration, snapshot age, device count by status, PCIe down-training, driver/firmware mismatch, queue/offload mismatch |

The C `vrouter-hwcap` module is a read-only VPP plugin, not a separate control-plane service and not a
packet graph node. Rust owns normalization, support decisions, API projection and snapshot publication.

