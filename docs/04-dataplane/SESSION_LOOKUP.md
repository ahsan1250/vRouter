# Session Lookup

> Document ID: VROUTER-DP-006 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Requirements

| Requirement | Target |
|---|---:|
| Concurrent sessions | 100,000 (design headroom 1,000,000) |
| Lookup latency | < 100 ns per lookup at 100K |
| Upstream key | PPPoE session ID/MAC or source IP |
| Downstream key | destination IP or delegated prefix |
| Update rate | 5,000 installs/s, 10,000 removals/s |
| Consistency | No packet sees a partially updated session |

## 2. Tables

| Table | Key | Value | Scope |
|---|---|---|---|
| `session_upstream_pppoe` | `(vrf, pppoe_session_id, mac)` | session entry | per worker |
| `session_upstream_ip` | `(vrf, src_ip)` | session entry | per worker |
| `session_downstream` | `(vrf, dst_ip)` | session entry | per worker |
| `session_downstream_pd` | `(vrf, dst_prefix)` | session entry | per worker |
| `session_by_id` | `session_id` | session entry | per worker + control plane |
| `session_index` | `(username, nas_id)` | session_id | control plane only |

The dataplane tables are per-worker to avoid locks. A session is installed on the worker that owns the
subscriber's queue; RSS affinity keeps the subscriber's flows on that worker.

## 3. Entry layout

| Field | Width | Notes |
|---|---|---|
| session_id | 64 | Unique |
| subscriber_id | 64 | Stable identity |
| vrf_id | 32 | Isolation |
| inside_ip | 128 | IPv4 mapped or IPv6 |
| outside_ip | 128 | NAT binding |
| pppoe_session_id | 16 | PPPoE only |
| client_mac | 48 | PPPoE/IPoE |
| qos_handle | 32 | HQoS node |
| acl_handle | 32 | Ingress ACL |
| nat_handle | 32 | NAT policy |
| flags | 16 | IPv4/IPv6, PD, static |
| last_seen | 64 | Monotonic |
| generation | 32 | Config generation |
| **Total** | **~256 B** | Cache-line aligned |

## 4. Hashing

- 64-bit hash (SipHash or xxHash with a per-boot seed) over the key.
- Bucket count is a power of two, sized for a 0.5 load factor at 1M entries.
- Each bucket holds 8 entries; overflow uses a bounded chain or open addressing with a probe limit.
- Hash seed is stable for the boot; changing it requires a full reinstall.
- Collision attacks are mitigated by the per-boot seed and key length.

## 5. Concurrency

```mermaid
sequenceDiagram
  participant CP as subscriber service
  participant DPI as dp-agent
  participant W as worker table
  CP->>DPI: InstallSession(entry, generation)
  DPI->>W: publish new entry (RCU)
  W-->>DPI: ok
  DPI-->>CP: installed
  Note over W: Readers see old or new, never partial
  CP->>DPI: RemoveSession(session_id, generation)
  DPI->>W: unlink, defer free
  W->>W: grace period, free
```

- Writes are single-writer per table (the worker's control thread).
- Reads are lock-free.
- Removal unlinks first, then frees after a grace period (RCU).
- Updates (QoS/ACL change) replace the entry atomically; in-flight packets use the old entry.

## 6. Scale and memory

| Entries | Entry size | Table overhead | Total |
|---:|---:|---:|---:|
| 100,000 | 256 B | 2x | ~51 MB |
| 1,000,000 | 256 B | 2x | ~512 MB |

Per-worker replication multiplies the table by worker count if every worker holds every session. The
design avoids this by pinning subscribers to workers via RSS; only sessions active on a worker are
installed there. A fallback shared table exists for flows that migrate, with a slower lookup path.

## 7. Failure handling

| Failure | Behavior |
|---|---|
| Table full | Reject new session, alarm, keep existing |
| Hash collision chain overflow | Reject insert, alarm |
| Worker restart | Sessions for that worker reinstalled from control plane |
| Dataplane restart | All sessions reinstalled before ready |
| Stale entry | Generation check; periodic audit removes stale entries |
| Duplicate session ID | Reject install, alarm |

## 8. Debugging

- `show subscriber session` by ID, username, IP, MAC.
- `show dataplane session-table` for table occupancy and collisions.
- Sampled lookup trace with key and result.
- Per-worker hit/miss counters.

## 9. Related documents

- `../02-subsystems/PPPOE.md`, `../02-subsystems/IPOE.md`
- `PACKET_PIPELINE.md`, `MEMORY_OWNERSHIP.md`
- `../10-decisions/ADR-0008.md`
