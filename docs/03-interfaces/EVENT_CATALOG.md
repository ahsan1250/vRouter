# Event Catalog

> Document ID: VROUTER-IF-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 2 | Last updated: 2026-12-03

## 1. Envelope

Every event has:

```text
event_id        UUIDv7
event_type      string
occurred_at     timestamptz (UTC)
source_service  string
generation      uint64
subject         typed reference
severity        info | warning | major | critical
correlation_id  UUID
causation_id    UUID
payload         oneof
schema_version  uint16
```

Delivery:

- Control-plane events: at-most-once over gRPC streams, plus snapshots for recovery.
- Compliance/accounting events: at-least-once via broker abstraction, deduplicated by `event_id`.
- Ordering is guaranteed per subject, not globally.
- Consumers must be idempotent.

## 2. Event registry

| Event | Producer | Consumers | Key payload |
|---|---|---|---|
| `config.committed` | config | all managers, API | generation, diff_hash, actor |
| `config.rollback` | config | all managers, API | from_generation, to_generation, reason |
| `config.validation.failed` | config | API | object_path, error_code |
| `routing.route.changed` | routing | telemetry, API | vrf, prefix, source, next_hops |
| `routing.converged` | routing | telemetry | duration_ms, prefixes |
| `routing.bgp.peer.up` | routing | telemetry, API | peer, asn, duration |
| `routing.bgp.peer.down` | routing | telemetry, API | peer, reason, duration |
| `routing.bgp.prefix.threshold` | routing | telemetry | peer, count, threshold |
| `routing.ospf.neighbor.up/down` | routing | telemetry | area, neighbor, reason |
| `routing.ospf.spf.run` | routing | telemetry | duration_ms, nodes |
| `routing.isis.neighbor.up/down` | routing | telemetry | level, neighbor, reason |
| `routing.isis.spf.run` | routing | telemetry | duration_ms, nodes |
| `routing.bfd.session.up/down` | routing | telemetry | neighbor, reason |
| `routing.vrf.created/deleted` | routing | telemetry, API | vrf, generation |
| `subscriber.session.activated` | subscriber | telemetry, log, API | session_id, subscriber, ip, policy |
| `subscriber.session.terminated` | subscriber | telemetry, log, API | session_id, cause, duration, octets |
| `subscriber.session.updated` | subscriber | telemetry | session_id, changed_fields |
| `subscriber.pppoe.discovery` | subscriber | telemetry | interface, mac, message |
| `subscriber.ipoe.bound` | subscriber | telemetry, log | mac, ip, lease_id |
| `subscriber.ipoe.expired` | subscriber | telemetry, log | lease_id, reason |
| `subscriber.pool.exhausted` | subscriber | telemetry, API | pool, vrf |
| `subscriber.pool.utilization` | subscriber | telemetry | pool, percent, threshold |
| `subscriber.dhcp.conflict` | subscriber | telemetry | ip, mac |
| `aaa.radius.server.down/up` | subscriber | telemetry | server, reason |
| `aaa.radius.auth.failure` | subscriber | telemetry | server, reason (no credentials) |
| `aaa.radius.accounting.spooled` | subscriber | telemetry | depth, oldest_age |
| `nat.mapping.created/released` | policy | log, telemetry | binding fields |
| `nat.block.allocated/released` | policy | log, telemetry | subscriber, outside_ip, range |
| `nat.det44.bound/released` | policy | log, telemetry | subscriber, range |
| `nat.exhausted` | policy | telemetry, API | pool, outside_ip, scope |
| `nat.static.conflict` | policy | telemetry | mapping, conflict |
| `qos.policy.applied` | policy | telemetry | subject, policy, generation |
| `qos.policy.dropped` | policy | telemetry | subject, queue, drops |
| `acl.deny.threshold` | policy | telemetry | acl, entry, rate |
| `system.health.degraded` | telemetry | API, SNMP | service, reason |
| `system.service.restarted` | telemetry | API, SNMP | service, count |
| `system.hardware.inventory.updated` | hwprobe | telemetry, API | snapshot_generation, support_status, adapter_count |
| `system.hardware.inventory.stale` | hwprobe | telemetry, API | snapshot_generation, snapshot_age_seconds |
| `system.hardware.device.rejected` | hwprobe | telemetry, API, audit | pci_bdf, model, support_status, reason (no serial number) |
| `system.upgrade.started/completed/failed` | system | API, SNMP | version, result |
| `dataplane.reconcile.started/completed` | dp-agent | telemetry | scope, duration |
| `dataplane.error` | dp-agent | telemetry, API | object, error_code |
| `compliance.record.written` | log | telemetry | event_id, type |
| `compliance.loss` | log | telemetry, API | stage, count |
| `auth.login.success/failure` | API | telemetry, audit | actor, source, method |
| `auth.access.denied` | API | telemetry, audit | actor, action, resource |

## 3. Payload schemas

Payloads are defined in `protobuf/events.proto`. Each event type maps to a message in a `oneof`.
Consumers must ignore unknown fields and tolerate unknown enum values.

## 4. Subscription filters

Filters: event type prefix, subject type/id, severity, generation. A subscription without a filter
requires `admin`. Resume tokens are opaque and expire after 24 h.

## 5. Retention and replay

- Control-plane events: 24 h in memory/stream buffer; snapshots for older state.
- Compliance events: per retention policy.
- Replay is supported for compliance topics; control-plane events are not replayed to avoid
  re-applying stale state.

## 6. Related documents

- `SERVICE_CONTRACTS.md`, `INTERNAL_APIS.md`
- `protobuf/events.proto`
- `../01-architecture/CONTROL_PLANE_ARCHITECTURE.md`
