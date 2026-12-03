# FIB Design

> Document ID: VROUTER-DP-007 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Requirements

| Requirement | Target |
|---|---:|
| IPv4 routes | 2,000,000 |
| IPv6 routes | 1,000,000 |
| Lookup latency | < 100 ns |
| ECMP next hops | 64 |
| VRFs | 1,000 |
| Update rate | 10,000 routes/s |
| Convergence | see `../02-subsystems/ROUTING.md` |

## 2. Data structures

| Structure | Use | Notes |
|---|---|---|
| IPv4 Mtrie | Longest-prefix match | VPP `ip4-lookup`; 16-8-8 stride |
| IPv6 Mtrie | Longest-prefix match | VPP `ip6-lookup`; 16-8-8-8-... |
| Bihash | Host routes, /32 and /128 | Bounded, RCU-friendly |
| Adjacency table | Rewrite and next-hop | Per egress interface |
| ECMP group | Up to 64 next hops | Hash-selected member |
| VRF table | Per-VRF root | Lookup key includes VRF ID |

VPP owns the data structures; the control plane owns the desired state and programs it through the
binary API.

## 3. Lookup path

```mermaid
flowchart LR
  P[Packet + VRF] --> T{IPv4 or IPv6}
  T -->|IPv4| M4[ip4 Mtrie]
  T -->|IPv6| M6[ip6 Mtrie]
  M4 --> A[Adjacency]
  M6 --> A
  A --> E{ECMP?}
  E -->|yes| H[Hash select]
  E -->|no| R[Rewrite]
  H --> R
```

- The VRF ID selects the table root; no per-packet VRF string lookup.
- A /32 or /128 host route may be in bihash for speed; the Mtrie remains authoritative.
- ECMP hash uses the flow 5-tuple and a per-boot seed; member selection is stable per flow.
- Recursive next hops are resolved in the control plane before programming; the dataplane only sees
  resolved adjacencies.

## 4. Programming

```mermaid
sequenceDiagram
  participant RIB as RIB
  participant FIB as FIB manager
  participant DPI as dp-agent
  participant VPP
  RIB->>FIB: best path + generation
  FIB->>FIB: resolve, build ECMP, diff shadow
  FIB->>DPI: Stage(add/del batch)
  DPI->>VPP: ip_route_add_del / ip6_route_add_del
  VPP-->>DPI: result
  DPI-->>FIB: applied
  FIB->>FIB: commit shadow
```

- Adds and deletes are batched; withdrawals first.
- A route update is a replace, not a delete+add, where the API supports it.
- Adjacency changes are programmed before route changes that reference them.
- Failed programming leaves the shadow unchanged; retry with backoff.

## 5. ECMP

- Group members: adjacency index, weight (equal only in v1), interface.
- Member addition/removal is atomic; the group is replaced, not mutated in place.
- Hash polarization detection: compare per-member counters to expected distribution.
- A member down triggers group rebuild and route withdrawal if no members remain.

## 6. VRF and isolation

- Each VRF has a separate Mtrie root and adjacency namespace.
- Overlapping prefixes are safe because the lookup key includes VRF.
- Route leaking installs a route in the target VRF with a distinct source and a loop-prevention tag.
- A VRF deletion removes its FIB table only after all routes are withdrawn.

## 7. Memory

| Object | Size | 2M IPv4 + 1M IPv6 |
|---|---:|---:|
| Mtrie nodes | ~64 B average | ~192 MB |
| Adjacencies | 64 B | ~64 MB (1M) |
| ECMP groups | 256 B | ~16 MB (64K groups) |
| Bihash entries | 48 B | ~48 MB (1M) |
| **Total** | | **~320 MB** |

Actual usage depends on prefix distribution and is measured in the benchmark plan.

## 8. Failure handling

| Failure | Behavior |
|---|---|
| Table full | Reject new routes, alarm, keep existing |
| Programming failure | Retry, keep last known good FIB, alarm |
| VPP restart | Full reconciliation from shadow |
| Adjacency missing | Route not installed; count and alarm |
| ECMP member down | Rebuild group; withdraw if empty |
| Shadow corruption | Rebuild from RIB; alarm |

## 9. Debugging

- `show ip route`, `show ipv6 route`, `show ip fib`, `show ipv6 fib`.
- Per-prefix lookup trace with VRF and result.
- ECMP member counters.
- Reconciliation diff report.

## 10. Related documents

- `../02-subsystems/ROUTING.md`, `../02-subsystems/BGP.md`
- `PACKET_PIPELINE.md`
- `../10-decisions/ADR-0006.md`
