# gRPC Specification

> Document ID: VROUTER-IF-007 | Version: 0.1.2-draft | Status: Draft for review
> Phase: 2 | Last updated: 2026-12-05

## 1. Transport and conventions

- HTTP/2 over Unix domain socket for internal; TLS for external gRPC.
- Protobuf proto3; field numbers never reused.
- Deadlines required; default 10 s, DPI apply 30 s, reconcile 60 s.
- Metadata: `x-request-id`, `x-actor`, `x-generation`, `x-tenant`.
- Errors use `google.rpc.Status` with `code` from the registry and `retryable` detail.

## 2. Services

| Service | Proto | Methods |
|---|---|---|
| `SystemService` | `system.proto` | GetVersion, GetHealth, GetResources, ListProcesses, GetHardware, GetDataplaneStats, Upgrade |
| `ConfigService` | `config.proto` | GetCandidate, ApplyCandidate, Validate, Commit, Rollback, GetRunning, GetStartup, Watch |
| `InterfaceService` | `interface.proto` | List, Get, GetCounters, Watch |
| `RoutingService` | `routing.proto` | GetIpv4Routes, GetIpv6Routes, GetBgpPeers, ResetBgpPeer, GetOspfNeighbors, GetIsisNeighbors, ListVrfs, Watch |
| `SubscriberService` | `subscriber.proto` | List, ListSessions, Get, Disconnect, GetSummary, GetPppoeStats, GetIpoeStats, ListPools, Watch |
| `RadiusGroupService` | `aaa.proto` | List, Get, Create, Update, Delete, TestEndpoint |
| `NatService` | `nat.proto` | ListTranslations, GetCgnatBindings, GetCgnatStats, ListStatic, CreateStatic, GetPbaBlocks, GetDet44Bindings |
| `QosService` | `qos.proto` | ListPolicies, GetInterfaceStats, GetHierarchyStats |
| `AclService` | `acl.proto` | ListPolicies, GetStats |
| `DataplaneService` | `dataplane.proto` | Stage, Apply, Abort, Reconcile, Dump |
| `TelemetryService` | `telemetry.proto` | Stream, GetSnapshot, ReadCounters |
| `AuditService` | `audit.proto` | Query, GetRecord, VerifyRange, Export |
| `EventService` | `events.proto` | Publish, Subscribe, GetSnapshot |

## 3. Key message shapes

### Config

```text
message CommitRequest {
  string txn_id = 1;
  string message = 2;
  uint64 base_generation = 3;
  uint32 confirmed_minutes = 4;
}
message CommitResponse {
  uint64 generation = 1;
  repeated ServiceResult results = 2;
  string audit_id = 3;
}
message ServiceResult {
  string service = 1;
  bool ok = 2;
  string error_code = 3;
  string detail = 4;
  uint64 duration_ms = 5;
}
```

### Dataplane

```text
message StageRequest {
  string txn_id = 1;
  uint64 generation = 2;
  repeated DpObject objects = 3;
}
message DpObject {
  string object_id = 1;
  DpObjectType type = 2;
  uint64 generation = 3;
  uint64 version = 4;
  Op op = 5;
  oneof payload {
    Interface iface = 10;
    Route route = 11;
    Session session = 12;
    NatBinding nat = 13;
    PbaBlock pba = 14;
    Det44Binding det44 = 15;
    QosHierarchy qos = 16;
    Acl acl = 17;
    Vrf vrf = 18;
  }
}
```

### Subscriber

```text
message Session {
  string session_id = 1;
  string subscriber_id = 2;
  string username = 3;
  string nas_id = 4;
  AccessType access = 5;
  string vrf = 6;
  repeated string ipv4 = 7;
  repeated string ipv6 = 8;
  repeated string delegated_prefixes = 9;
  string qos_policy = 10;
  string acl_policy = 11;
  string nat_policy = 12;
  SessionState state = 13;
  google.protobuf.Timestamp started_at = 14;
  uint64 input_octets = 15;
  uint64 output_octets = 16;
}
```

### Subscriber session listing

`SubscriberService` has two listing RPCs. They return the same `Session` and `SessionSummary` shapes
but serve different callers.

| RPC | Request | Backing REST operation | Use when |
|---|---|---|---|
| `List` | `ListSessionsRequest` (`state`, `interface`, `username`, `page`) | `GET /subscribers` | A caller needs the basic subscriber list, or an existing integration is pinned to `List`. |
| `ListSessions` | `ListSessionRecordsRequest` (`access_type`, `interface`, `vlan`, `qinq_outer_vlan`, `qinq_inner_vlan`, `radius_group`, `state`, `username`, `ip`, `client_mac`, `dual_stack`, `page`) | `GET /subscribers/sessions` | A caller needs the session-record view, especially filtering by access attachment, VLAN/QinQ, pinned RADIUS group or subscriber address. This is the backend for `show subscriber session`. |

`ListSessions` is additive and does not replace `List`. Neither RPC changes `GetSession` or
`Disconnect`, which remain keyed by `session_id`.

REST query names and protobuf field names are not always identical. The mapping is deliberate:

| REST query | Proto field | Type | Values / semantics |
|---|---|---|---|
| `type` | `access_type` | `string` | `pppoe` or `ipoe`; omitted means any |
| `dual_stack` | `dual_stack` | `bool` | `true`: dual-stack only; `false` or omitted: any. Only `true` is supported as a filter. |
| `vlan` | `vlan` | `uint32` | 802.1Q access VLAN |
| `qinq_outer_vlan` | `qinq_outer_vlan` | `uint32` | QinQ outer S-VLAN |
| `qinq_inner_vlan` | `qinq_inner_vlan` | `uint32` | QinQ inner C-VLAN |
| `radius_group` | `radius_group` | `string` | Pinned RADIUS group name |
| `client_mac` | `client_mac` | `string` | Client MAC address |

`access_type` is a string rather than an enum so a new access type does not require a protobuf enum
change; the REST contract currently restricts it to `pppoe` and `ipoe`.

Only `dual_stack=true` is supported as a filter. `false` and an omitted parameter both mean "no
filter"; there is no single-stack-only request in v1. The proto field remains a plain `bool` because
changing it to `optional bool` changes cardinality from implicit to explicit presence and fails
`buf breaking` against the change base.

## 4. Streaming

- `ConfigService.Watch` streams generation changes.
- `SubscriberService.Watch` streams session lifecycle.
- `RoutingService.Watch` streams route/peer changes.
- `TelemetryService.Stream` streams counter snapshots at the requested interval.
- `EventService.Subscribe` streams events with a resume token.
- All streams use bounded server buffers; slow consumers are disconnected with `RESOURCE_EXHAUSTED`.

## 5. Status codes

| gRPC code | When |
|---|---|
| `INVALID_ARGUMENT` | Schema/semantic validation |
| `UNAUTHENTICATED` | Missing/invalid credentials |
| `PERMISSION_DENIED` | RBAC failure |
| `NOT_FOUND` | Object missing |
| `ALREADY_EXISTS` | Duplicate object |
| `FAILED_PRECONDITION` | Generation mismatch, dependency down |
| `RESOURCE_EXHAUSTED` | Rate limit, table full |
| `ABORTED` | Transaction conflict |
| `DEADLINE_EXCEEDED` | Timeout |
| `UNAVAILABLE` | Dependency unavailable |
| `INTERNAL` | Unexpected error |

## 6. Compatibility

- `buf breaking` against the last release.
- Reserved field numbers for removed fields.
- Unknown enum values are handled as `UNSPECIFIED` with a log.
- Proto files are the source of truth for internal contracts.

## 7. Key proto files

| File | Contents |
|---|---|
| `common.proto` | IDs, timestamps, error, pagination, enums |
| `aaa.proto` | RadiusGroupService, named groups, auth/accounting endpoints, 802.1Q/QinQ VLAN matches, endpoint test |
| `config.proto` | ConfigService, candidate, commit, validation |
| `subscriber.proto` | SubscriberService, session, PPPoE/IPoE, pools |
| `routing.proto` | RoutingService, routes, BGP/OSPF/IS-IS/BFD, VRF |
| `nat.proto` | NatService, translations, CGNAT, PBA, DET44 |
| `qos.proto` | QosService, policies, hierarchies |
| `dataplane.proto` | DataplaneService, objects, transactions |
| `events.proto` | Event envelope and payloads |
| `telemetry.proto` | TelemetryService, counters |
| `audit.proto` | AuditService, records, verification |

## 8. Related documents

- `API_CATALOG.md`, `INTERNAL_APIS.md`, `ERROR_CODE_REGISTRY.md`
- `protobuf/`


## 10. Named RADIUS group contract

`RadiusGroupService` is hosted by the Rust `vrouter-subscriber` service and defined in
`protobuf/aaa.proto`. A group contains one authentication endpoint, one accounting endpoint,
independent security references and transaction settings, plus one or more attachment-scoped VLAN
matches. The `RadiusVlanMatch` oneof distinguishes 802.1Q from QinQ; QinQ selectors support exact,
range and explicitly configured wildcard values.

The Subscriber session contract carries the selected `radius_group_name`, `radius_group_id` and
`radius_group_generation`. The selected group and accounting endpoint are pinned for the lifetime
of that session. Group selection and validation remain Rust control-plane operations; no RADIUS
or group lookup is performed in the C/C++ packet dataplane.
