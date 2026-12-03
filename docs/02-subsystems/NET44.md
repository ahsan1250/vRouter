# NET44 (Network-Specific NAT44 Mapping)

> Document ID: VROUTER-SS-NAT-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Terminology warning

"NET44" is **not a single standardized IETF term**. Vendors use it for network-specific or static NAT44
mappings, sometimes 1:1 and sometimes subnet-to-subnet. This document defines the product meaning and
flags the standards question for owner/legal review before implementation.

**Product definition:** NET44 is a configured, non-dynamic NAT44 mapping between an inside network and
an outside network. It is not a port-block or deterministic-tuple mode. It has three sub-modes:

| Sub-mode | Mapping | Example |
|---|---|---|
| `one-to-one` | One inside host to one outside address, all ports | 10.0.0.10 <-> 203.0.113.10 |
| `subnet` | Inside subnet to outside subnet, 1:1 host mapping | 10.0.0.0/24 <-> 203.0.113.0/24 |
| `range` | Inside host to outside address with a fixed port range | 10.0.0.10 <-> 203.0.113.10:20000-20100 |

If the owner intends NET44 to mean a different standardized mechanism, this document must be revised
before implementation; see ADR-0010.

## 2. Behavior

- Mappings are explicit configuration objects, not allocated per session.
- A mapping is active only when the referenced inside address is reachable and the outside address is
  not conflicted.
- Subnet mode requires equal prefix sizes; asymmetric subnet sizes are rejected at commit.
- Port range mode reserves the range exclusively; dynamic NAT cannot use it.
- Return traffic is accepted only for the configured mapping; no dynamic fallback.
- Mappings survive restart because they are configuration, not runtime state.

## 3. Data model

| Field | Type | Notes |
|---|---|---|
| mapping_id | UUID | Stable |
| name | string | Unique per VRF |
| mode | enum | one-to-one, subnet, range |
| inside | inet/cidr | Host or subnet |
| outside | inet/cidr | Host or subnet |
| port_range | range | Only for range mode |
| protocol | enum | any/tcp/udp |
| enabled | bool | Admin state |
| description | string | Audit |

Validation rules:

- inside and outside prefix lengths must match for subnet mode;
- outside addresses must belong to a configured NAT pool or be explicitly allowed;
- no overlap with PBA/DET44/dynamic ranges;
- no duplicate outside address/port range in the same VRF.

## 4. Packet processing

```mermaid
flowchart LR
  IN[Packet] --> LOOK[Static mapping lookup]
  LOOK -->|hit| XLT[Translate]
  LOOK -->|miss| DYN[Dynamic NAT path or drop]
  XLT --> QOS[QoS]
  QOS --> FIB[FIB]
```

Lookup is a hash on `(vrf, inside_addr)` upstream and `(vrf, outside_addr, outside_port)` downstream.
Static entries are installed in a read-mostly table; updates use RCU.

## 5. Logging

- Mapping creation/modification/deletion is an audited configuration event.
- Per-flow logging is optional; if enabled, records use the standard NAT schema.
- Because the mapping is static, a lookup can resolve an outside address to an inside address without
  flow logs, but not to a subscriber unless the inside address is bound to a session.

## 6. Failure handling

| Failure | Behavior |
|---|---|
| Outside address conflict | Commit rejected with `VR-NAT-4002` |
| Inside host unreachable | Mapping inactive, alarm |
| Overlap with dynamic pool | Commit rejected |
| Dataplane restart | Mappings reinstalled from config |
| Control-plane restart | Mappings reloaded from config; no runtime state needed |

## 7. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `NatService.CreateStaticMapping` | gRPC | Config commit, audited |
| `NatService.GetStaticMappings` | gRPC | Filter by VRF |
| `NatService.DeleteStaticMapping` | gRPC | Refuses if referenced |
| `nat.static.conflict` | Event | Alarm |

## 8. Standards and compliance note

Before implementation, the owner must confirm:

1. whether NET44 means static 1:1, subnet mapping, or another vendor-specific mechanism;
2. which RFC/BBF specification, if any, is normative;
3. whether per-flow logging is required for this mode in the target jurisdiction.

Until confirmed, this document is the product definition and is not a compliance claim.

## 9. Related documents

- `NAT44.md`, `CGNAT.md`, `PBA.md`, `DET44.md`
- `../10-decisions/ADR-0010.md`
- `../07-compliance/CGNAT_LOGGING.md`
