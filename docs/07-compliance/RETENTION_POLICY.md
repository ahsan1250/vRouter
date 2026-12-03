# Retention Policy

> Document ID: VROUTER-CMP-004 | Version: 0.1.0-draft | Status: Draft for legal review
> Phase: 1 | Last updated: 2026-12-03

## 1. Principle

Retention is a **policy input**, not an engineering default. The product implements configurable
retention, legal hold, and audited deletion. It does not assert a lawful retention period.

## 2. Data classes

| Class | Examples | Default in code | Legal input required |
|---|---|---|---|
| Session records | login/logout, accounting | 90 days (placeholder) | Yes |
| NAT block/binding records | PBA, DET44 | 90 days (placeholder) | Yes |
| NAT per-flow records | NAPT flow logs | 30 days (placeholder) | Yes |
| Audit records | admin actions | 1 year (placeholder) | Yes |
| Operational logs | service logs | 30 days | No (operational) |
| Metrics | counters, alarms | 90 days | No |
| Backups | config, checkpoints | 30 days (placeholder) | No |

The placeholders above are **not recommendations**; they exist so the system has a value to run with in
a lab. Production deployment must set approved values.

### 2.1 Backup policy

Daily config backup alone is insufficient. The backup design must provide:

| Element | Requirement |
|---|---|
| Trigger | Backup on every successful commit, plus a daily full snapshot |
| Scope | Running config, startup config, subscriber/NAT checkpoints, audit chain head |
| Encryption | Encrypted at rest with a key from the keystore; never a plaintext tarball |
| Integrity | Manifest with SHA-256 and restore verification |
| Restore tests | Monthly automated restore into a lab node; result recorded |
| Logs | Separate retention and RPO from config backups |
| RPO/RTO | Defined per class after legal and operational input; not assumed here |
| Offsite | Optional encrypted copy to approved object storage |

A backup that cannot be restored within its RTO is treated as a failure, not a success.

## 3. Lifecycle

```mermaid
stateDiagram-v2
  [*] --> Active
  Active --> Archived: age > hot_retention
  Archived --> Deleted: age > total_retention
  Active --> Held: legal hold
  Archived --> Held: legal hold
  Held --> Archived: hold released
  Deleted --> [*]
```

- Hot: queryable in ClickHouse.
- Archive: compressed object storage, queryable with longer latency.
- Held: exempt from deletion until released by an authorized role.
- Deleted: removed from all stores, with a deletion audit record.

## 4. Configuration model

| Field | Description |
|---|---|
| class | session, nat_block, nat_flow, audit, ops |
| hot_days | Days in ClickHouse |
| total_days | Days before deletion |
| archive_enabled | Copy to object storage |
| legal_hold | Boolean, per class or per subject |
| deletion_window | Maintenance window for deletion |
| verification | Hash-chain verification before deletion |

Changes require `admin` plus an audit record. Shortening retention below the legal minimum must be
blocked by policy once the legal minimum is configured.

## 5. Deletion

- Deletion is performed by a dedicated job with a separate database role.
- Before deletion, the job verifies the chain for the affected range.
- A deletion manifest records row counts, time range, and hash.
- Legal hold prevents deletion and is checked first.
- Deletion is irreversible; backups are expired on their own schedule.
- A failed deletion is retried and alarmed; it is not silently skipped.

## 6. Legal hold

- Authorized roles: `compliance`, `admin` with approval.
- Hold applies to a subscriber, session, IP, or time range.
- Hold is audited and visible in the UI.
- Releasing a hold is audited and requires a reason.

## 7. Capacity planning

Use the formula in `../05-performance/MEMORY_BUDGET.md` section 7.1. For each class, compute:

```text
raw = events_per_day x record_bytes x total_days
disk = raw / compression_ratio
```

Do not size storage from a retention period until the period is legally approved.

## 8. Verification

- Monthly: verify a random 1% sample of chains.
- Before deletion: verify the full affected range.
- After restore: verify the restored range against the manifest.
- Failures raise a critical alarm and block further deletion.

## 9. Open questions

1. Approved retention per class.
2. Whether per-flow NAT logs are mandatory.
3. Legal hold duration and release authority.
4. Cross-border data residency.
5. Backup retention and destruction.
6. Breach notification requirements.

## 10. Related documents

- `PTA_REQUIREMENTS.md`, `CGNAT_LOGGING.md`, `AUDIT_ARCHITECTURE.md`
- `../05-performance/MEMORY_BUDGET.md`
