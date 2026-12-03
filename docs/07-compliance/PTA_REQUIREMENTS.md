# PTA Requirements

> Document ID: VROUTER-CMP-001 | Version: 0.1.0-draft | Status: Draft for legal review
> Phase: 1 | Last updated: 2026-12-03

## 1. Status and disclaimer

This document describes the **technical capabilities** required to support PTA (Pakistan
Telecommunication Authority) logging obligations. It does **not** assert legal compliance. Retention
periods, mandatory fields, access procedures, and export formats must be confirmed by legal counsel and
the regulator before the product is represented as compliant.

Assumption A-04: PTA means Pakistan Telecommunication Authority. If the target jurisdiction differs,
this document must be replaced, not edited casually.

## 2. Required event types

| Event | Description | Minimum fields |
|---|---|---|
| Session login | Subscriber session activated | username, subscriber ID, session ID, NAS ID, inside IP, start time |
| Session logout | Session terminated | session ID, stop time, duration, cause, octets |
| NAT allocation | Mapping/block created | subscriber, inside IP/port, outside IP/port, protocol, start time |
| NAT release | Mapping/block removed | same, end time, release cause |
| PBA block allocation | Port block assigned | subscriber, outside IP, block range, start time |
| PBA block release | Port block removed | same, end time |
| DET44 binding | Deterministic range assigned | subscriber, inside IP, outside IP, range, start/end |
| Authentication failure | Failed login | username (if present), MAC, reason, time |
| CoA/Disconnect | Policy change or forced logout | session ID, cause, time, actor |
| Config/audit | Administrative change | actor, object, before/after hash, time |

## 3. Required fields

The following fields must be representable for every applicable event. "Applicable" means the field is
present when the event type has that dimension.

| Field | Type | Notes |
|---|---|---|
| subscriber_username | string | From RADIUS/PPPoE/DHCP |
| subscriber_id | UUID/string | Stable internal ID |
| session_id | UUID/string | Correlates session and NAT events |
| nas_id | string | Configured NAS identifier |
| nas_ip | inet | Management/source address |
| inside_ip | inet | Subscriber/private address |
| outside_ip | inet | Public/shared address |
| inside_port | uint16 | 0 if not applicable |
| outside_port | uint16 | 0 if not applicable |
| protocol | uint8/string | TCP/UDP/ICMP/other |
| source_ip / source_port | inet/uint16 | Where required |
| destination_ip / destination_port | inet/uint16 | Where required |
| port_block_start / end | uint16 | PBA |
| allocation_id | UUID | NAT mapping/block |
| event_type | enum | Login/logout/allocation/release |
| event_time | timestamptz | UTC, RFC 3339 |
| time_zone | string | Display/export only; storage UTC |
| session_start / end | timestamptz | UTC |
| duration_seconds | uint64 | Derived |
| accounting_event_id | string | RADIUS Acct-Session-Id |
| correlation_id | UUID | Cross-system tracing |
| cause | string | Terminate/release reason |
| integrity_hash | bytes | Chain hash |

## 4. Lookup requirements

The system must support:

| Query | Input | Output | Target latency |
|---|---|---|---|
| Subscriber to sessions | username/ID + time range | sessions | <= 5 s (30 days) |
| IP to subscriber | inside IP + time | subscriber/session | <= 5 s |
| Outside IP/port to subscriber | outside IP + port + time | subscriber/session | <= 5 s |
| Session to NAT allocations | session ID | allocations | <= 2 s |
| Time-range report | start/end + filters | export | <= 60 s for 1M rows |
| Reverse lookup | outside tuple | inside tuple + subscriber | <= 5 s |

## 5. Access control and privacy

- Only authorized roles (`auditor`, `compliance`) may query logs.
- Every query is audited with actor, query, time, and row count.
- Exports are watermarked and access-controlled.
- Data minimization: only fields required by the approved specification are stored.
- PII is encrypted at rest and in transit.
- No payload capture unless explicitly authorized and audited.
- Lawful intercept, if required, is a separate controlled capability with legal approval; it is not
  designed in this document.

### 5.1 Lawful access extensibility (out of v1 scope)

Lawful access is not implemented in v1. The architecture must still make it addable without weakening
the baseline:

- **Authorization:** a dedicated role with dual control and a break-glass procedure; no shared admin
  account.
- **Audit:** every request, approval, query, export, and denial is recorded in the tamper-evident audit
  chain, including the requesting authority and legal reference.
- **Data path:** access is read-only against the compliance store; no hook in the forwarding path.
- **Interface:** a versioned, authenticated API boundary; no direct database access for requesters.
- **Minimization:** only fields approved by the legal specification are exposed; payload capture is a
  separate capability.
- **Extensibility:** the event schema and lookup API must not require a redesign to add an authorized
  access workflow.

Until legal approval and a separate design exist, the product must not advertise lawful intercept.

## 6. Retention

Retention is a **legal input**, not an engineering default. The system supports configurable retention
per event class, legal hold, and deletion with audit. See `RETENTION_POLICY.md`.

No retention period is asserted in this document. A deployment must be configured with the period
approved by the regulator and legal counsel.

## 7. Export formats

- CSV with a documented header and UTF-8 encoding.
- JSON Lines with a versioned schema.
- Parquet for bulk analytics.
- Optional SFTP/HTTPS push to an approved archive.
- Every export includes a manifest with row count, time range, hash, and schema version.

## 8. Open legal questions

1. Exact retention period per event class.
2. Whether per-flow NAT logging is required, or block/binding logs suffice.
3. Required time synchronization accuracy and timestamp format.
4. Lawful access procedure and authentication of requesting authorities.
5. Data residency and encryption requirements.
6. Whether session metadata or payload must be retained.
7. Penalties and breach notification obligations.

Until these are answered, the product must not claim PTA compliance.

## 9. Related documents

- `CGNAT_LOGGING.md`, `AUDIT_ARCHITECTURE.md`, `RETENTION_POLICY.md`
- `../02-subsystems/CGNAT.md`, `../02-subsystems/PBA.md`, `../02-subsystems/DET44.md`
