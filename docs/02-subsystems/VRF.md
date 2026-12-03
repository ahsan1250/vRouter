# VRF Subsystem

> Document ID: VROUTER-SS-RT-005 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Purpose

VRF provides isolated routing and forwarding contexts. Each VRF has its own RIB, FIB, interfaces,
routing protocol instances, subscriber pools, NAT policy, QoS policy, and ACL attachments.

### 1.1 VRF is not multi-tenancy

v1 is a single-operator system. VRF, subscriber isolation, and RBAC are isolation mechanisms, not a
tenant product:

| Concept | What it isolates | What it does not provide |
|---|---|---|
| VRF | Routing/forwarding and per-VRF policy | Tenant administration, quotas, billing, self-service |
| Subscriber isolation | Per-subscriber sessions and policy | Tenant-level API scoping or delegated administration |
| RBAC | Operator permissions on shared resources | Tenant ownership of objects or per-tenant roles |
| Multi-tenancy (not in v1) | Tenant-scoped objects, quotas, admin domains | Requires a separate design and data model |

Do not describe VRF as a tenant boundary in customer documentation.

## 2. Model

| Object | Attributes | Constraints |
|---|---|---|
| VRF | name, ID, route distinguisher, description, import/export policy | Name unique, ID 1-65535 |
| Interface binding | interface, VRF, IPv4/IPv6 addresses | An interface belongs to one VRF |
| Route target | import/export RT list | Only for supported leaking modes |
| Pool binding | address pool, VRF | Pool belongs to one VRF |
| NAT binding | NAT instance, VRF | One NAT instance per VRF in v1 |
| QoS binding | policy, VRF/interface/subscriber | Policy can be shared |

The default VRF is `default` with ID 0 and cannot be deleted or renamed.

## 3. Forwarding isolation

- The dataplane FIB lookup key includes the VRF ID.
- Session lookup keys include the VRF ID, so identical subscriber IPs in different VRFs do not collide.
- NAT pools and mappings are per VRF; no translation crosses VRFs.
- ACLs are attached per VRF/interface and evaluated with the VRF context.
- Counters are per VRF where the dataplane supports it; otherwise aggregated and labeled.

## 4. Route leaking

v1 supports limited leaking:

- connected/static routes exported to another VRF via an explicit route map;
- BGP VPNv4/VPNv6 only when both VRFs are configured for the same route target and the address family
  is enabled;
- no transitive MPLS label distribution.

Leaking is implemented by importing selected routes into the target RIB with a distinct source and
administrative distance. Loops are prevented by origin VRF tagging and a max leak depth of 1.

## 5. Lifecycle

```mermaid
stateDiagram-v2
  [*] --> Defined
  Defined --> Active: interfaces bound
  Active --> Draining: delete requested
  Draining --> Deleted: interfaces/sessions removed
  Active --> Active: policy update
  Defined --> Deleted: no references
```

Deleting a VRF with bound interfaces, sessions, pools, or NAT instances fails with `VR-RT-5101`.
The operator must drain or move resources first.

## 6. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `RoutingService.CreateVrf` | gRPC | Config commit |
| `RoutingService.DeleteVrf` | gRPC | Refuses if referenced |
| `RoutingService.GetVrfs` | gRPC | Includes resource counts |
| `routing.vrf.created/deleted` | Event | Includes generation |
| `routing.vrf.resource.warning` | Event | Approaching limits |

## 7. Limits

| Resource | Limit |
|---|---:|
| VRFs | 1,000 |
| Interfaces per VRF | 4,096 |
| Routes per VRF | 2,000,000 |
| Subscribers per VRF | 100,000 |
| NAT instances per VRF | 1 |

## 8. Failure handling

- A VRF whose protocol instance crashes keeps its FIB; routes become stale and are withdrawn after the
  restart timer.
- A VRF with an invalid route target rejects the commit; other VRFs are unaffected.
- Deleting the last interface of a VRF does not delete the VRF; it becomes inactive.
- Configuration rollback restores the previous VRF set and rebinds interfaces atomically.

## 9. Related documents

- `ROUTING.md`, `BGP.md`, `NAT44.md`, `QOS.md`
- `../03-interfaces/protobuf/routing.proto`
