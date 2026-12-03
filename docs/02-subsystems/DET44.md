# DET44 (Deterministic NAT44)

> Document ID: VROUTER-SS-NAT-005 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Standard

DET44 implements deterministic address mapping per **RFC 7422**, "Deterministic Address Mapping to
Reduce Logging in Carrier-Grade NATs." The outside address and port are a deterministic function of the
inside address, inside port, and configured pool parameters. No per-flow allocation state is required
to resolve a mapping; the subscriber-to-range binding is sufficient.

DET44 is not interchangeable with PBA or NET44. PBA allocates blocks dynamically; DET44 derives the
mapping arithmetically. NET44 is a configured static mapping (see `NET44.md`).

## 2. Mapping model

Inputs:

- inside IPv4 address;
- inside transport port (or ICMP identifier);
- outside pool (address range);
- port range per subscriber (for example, 1024 ports);
- a configured hash seed.

Outputs:

- outside IPv4 address;
- outside port within the subscriber's range.

Algorithm (conceptual):

```text
h        = H(seed, inside_addr)
outside  = pool_base + (h mod pool_size)
range_ix = (h / pool_size) mod ranges_per_address
base     = range_start + range_ix * range_size
outside_port = base + (H(seed2, inside_addr, inside_port) mod range_size)
```

Collisions within a range are resolved by bounded probing or by dropping when the range is full. The
exact hash and probe sequence are part of the implementation contract and must be stable across
restarts and software upgrades; changing them changes historical mappings and is a breaking change.

## 3. Capacity planning

| Parameter | Constraint |
|---|---|
| Outside addresses | 1 to 65,536 |
| Port range size | 512 to 16,384 |
| Ranges per outside address | floor(64512 / range_size) |
| Subscribers per outside address | ranges_per_address |
| Total subscribers | outside_addresses x ranges_per_address |

Example: /24 pool (256 addresses), range 1024 -> 62 ranges per address -> 15,872 subscribers. A /20
(4,096 addresses) -> 253,952 subscribers. Sizing must be validated against the target subscriber count
and port demand.

## 4. State

DET44 needs only:

- the configured pool and range parameters;
- the subscriber binding: inside IP, outside IP, range base/size, validity window;
- a reverse index for logging and lookup.

Per-flow NAT session entries are still required for connection tracking (timeouts, TCP state), but
their outside tuple is derived, not allocated. This reduces allocation contention and logging volume.

## 5. Logging

| Event | When | Contents |
|---|---|---|
| `nat.det44.bound` | Session activation | subscriber, inside IP, outside IP, range, timestamps |
| `nat.det44.released` | Session termination | same, release reason |
| `nat.det44.conflict` | Range collision overflow | subscriber, range, timestamp |

Because the mapping is reproducible, a query for an outside IP/port at a given time can compute the
inside tuple from the binding table plus the algorithm, without per-flow logs. Per-flow logging remains
optional for troubleshooting and is disabled by default.

## 6. Constraints and caveats

- The algorithm must be deterministic across all workers and restarts.
- Changing the pool size, range size, or seed invalidates historical mappings; a migration plan and
  audit record are mandatory.
- Port parity and well-known port exclusions must be defined; the implementation must document how
  they interact with the hash.
- Some applications require consecutive ports; DET44 does not guarantee them.
- ICMP error translation requires the embedded packet to recompute the mapping.
- DET44 is not a substitute for legal review; the jurisdiction may still require per-flow logs.

## 7. Failure handling

| Failure | Behavior |
|---|---|
| Range overflow | Drop new flows for affected subscriber; alarm; existing flows continue |
| Pool misconfiguration | Commit rejected; no runtime change |
| Hash seed change | Requires maintenance window and audit; old bindings drained |
| Dataplane restart | Bindings restored; mappings recomputed identically |
| Checkpoint missing | Rebuild bindings from session state and config; verify against logs |

## 8. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `NatService.CreateDet44Instance` | gRPC | Pool, range, seed |
| `NatService.GetDet44Bindings` | gRPC | By subscriber/inside/outside |
| `NatService.ResolveDet44` | gRPC | Lookup by outside tuple and time |
| `nat.det44.bound/released` | Event | Compliance |
| `DataplaneService.InstallDet44Binding` | gRPC | DPI |

## 9. Test requirements

- RFC 7422 mapping reproducibility across restarts and workers.
- Collision handling at range boundaries.
- Historical resolution: given outside tuple and time, return the correct subscriber.
- Pool/range resize migration and rollback.
- Logging completeness for bindings.
- Interoperability with TCP, UDP, ICMP, and fragmented traffic.

## 10. Related documents

- `NAT44.md`, `CGNAT.md`, `PBA.md`, `NET44.md`
- `../07-compliance/CGNAT_LOGGING.md`
- `../10-decisions/ADR-0010.md`
