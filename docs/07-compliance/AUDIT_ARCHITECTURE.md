# Audit Architecture

> Document ID: VROUTER-CMP-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Purpose

Provide a tamper-evident record of administrative and security-relevant actions, separate from
operational logs and CGNAT records. Audit records answer who did what, when, from where, and with what
result.

## 2. Audited events

| Category | Events |
|---|---|
| Authentication | login success/failure, logout, MFA change, password change |
| Authorization | role grant/revoke, permission change, denied command |
| Configuration | candidate edit, validate, commit, rollback, delete |
| Security | key rotation, certificate change, secret update, secure boot event |
| Subscriber | forced disconnect, CoA, policy override |
| System | service start/stop, upgrade, rollback, safe-mode boot |
| Data access | audit query, log export, retention change, legal hold |
| Integrity | hash-chain verification, verification failure |

## 3. Record schema

```text
audit_id          UUIDv7
event_time        timestamptz (UTC)
actor_type        human | service | system
actor_id          string
actor_source_ip   inet
auth_method       oidc | mtls | ssh | local | service
action            string (verb)
object_type       string
object_id         string
before_hash       sha256
after_hash        sha256
result            success | denied | error
error_code        string
correlation_id    UUID
prev_hash         sha256
record_hash       sha256
schema_version    uint16
```

`record_hash = SHA256(canonical_fields || prev_hash)`. The first record in a chain uses a genesis hash
stored in the configuration.

## 4. Storage and chain

```mermaid
flowchart LR
  SVC[services] -->|append| WAL[(Local WAL)]
  WAL --> PG[(PostgreSQL audit)]
  PG -->|anchor| CH[(ClickHouse archive)]
  PG -->|verify| API[Audit API]
```

- Writes are append-only; no update or delete API for audit rows.
- The database role used by services has INSERT and SELECT only; DELETE is restricted to the retention
  job with a separate role and audit.
- A local WAL protects against database outage; records replay in order.
- Periodic anchors (every 1,000 records or 5 minutes) store the chain head in a separate table.
- ClickHouse archive is read-only for query and long-term retention.

## 5. Query and verification

| API | Purpose | Access |
|---|---|---|
| `AuditService.Query` | Filter by actor, action, object, time | auditor/admin |
| `AuditService.GetRecord` | Single record by ID | auditor/admin |
| `AuditService.VerifyRange` | Recompute chain for a range | auditor |
| `AuditService.Export` | Signed export | compliance |
| `AuditService.GetAnchors` | Chain heads | auditor |

Verification returns the first broken record if any. A broken chain raises a critical alarm and blocks
security-relevant configuration commits until resolved.

## 6. Access control

- `auditor`: read and verify, no config.
- `admin`: read; cannot delete audit rows.
- `compliance`: query and export CGNAT/audit records; cannot change config.
- Service accounts: append only, scoped to their service identity.
- All audit queries are themselves audited.

## 7. Failure handling

| Failure | Behavior |
|---|---|
| Database unavailable | WAL spools; security-relevant commits blocked if WAL full |
| WAL corruption | Fail closed; alarm; operator recovery procedure |
| Chain mismatch | Critical alarm; block config commits; preserve evidence |
| Clock skew | Record both local monotonic and wall clock; alarm if > 1 s |
| Disk full | Stop accepting new audit records; block commits; alarm |
| Archive unavailable | Keep local; retry; alarm after threshold |

## 8. Retention

Audit records follow the retention policy in `RETENTION_POLICY.md`. Deletion is performed by a dedicated
job with its own audit record; legal hold overrides deletion. No audit record is deleted by a normal
configuration action.

## 9. Related documents

- `PTA_REQUIREMENTS.md`, `CGNAT_LOGGING.md`, `RETENTION_POLICY.md`
- `../06-security/SECURITY_ARCHITECTURE.md`
- `../03-interfaces/protobuf/audit.proto`
