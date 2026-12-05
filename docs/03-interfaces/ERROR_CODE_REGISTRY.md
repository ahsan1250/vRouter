# Error Code Registry

> Document ID: VROUTER-IF-008 | Version: 0.2.1 | Status: Draft for review; hwprobe hardening codes added
> Phase: 2 | Last updated: 2026-12-05

## 1. Format

`VR-<DOMAIN>-<NNNN>`: domain is a short uppercase token; number is stable and never reused.
Every error has an HTTP status, a gRPC status, a retryable flag, and a user-facing message.

## 2. Domains

| Prefix | Domain |
|---|---|
| VR-SYS | System, health, resources |
| VR-CFG | Configuration, commit, validation |
| VR-SUB | Subscriber, PPPoE, IPoE, DHCP, pools |
| VR-NAT | NAT44, CGNAT, PBA, DET44, NET44 |
| VR-RT | Routing, RIB/FIB, BGP/OSPF/IS-IS, VRF |
| VR-AAA | RADIUS, accounting, CoA |
| VR-QOS | QoS/HQoS |
| VR-SEC | ACL, security policy |
| VR-AUTH | Authentication, RBAC |
| VR-DB | Database, persistence |
| VR-HW | Hardware, NIC, hugepages |
| VR-LOG | Logging, compliance pipeline |
| VR-DP | Dataplane programming |

## 3. System

| Code | Message | HTTP | gRPC | Retryable |
|---|---|---|---|---|
| VR-SYS-1001 | Service not ready | 503 | UNAVAILABLE | Yes |
| VR-SYS-1002 | Dependency unavailable | 503 | UNAVAILABLE | Yes |
| VR-SYS-1003 | Operation timed out | 504 | DEADLINE_EXCEEDED | Yes |
| VR-SYS-1010 | Invalid query parameter | 400 | INVALID_ARGUMENT | No |
| VR-SYS-1020 | Rate limit exceeded | 429 | RESOURCE_EXHAUSTED | Yes |
| VR-SYS-1031 | Service degraded; writes rejected | 503 | FAILED_PRECONDITION | Yes |
| VR-SYS-1040 | Upgrade failed; rollback required | 500 | INTERNAL | No |

## 4. Configuration

| Code | Message | HTTP | gRPC | Retryable |
|---|---|---|---|---|
| VR-CFG-2001 | Schema validation failed | 400 | INVALID_ARGUMENT | No |
| VR-CFG-2002 | Semantic validation failed | 422 | INVALID_ARGUMENT | No |
| VR-CFG-2003 | Referenced object missing | 422 | FAILED_PRECONDITION | No |
| VR-CFG-2004 | Candidate generation mismatch | 409 | ABORTED | Yes |
| VR-CFG-2005 | Commit failed; rolled back | 500 | ABORTED | Yes |
| VR-CFG-2006 | Dry-run rejected by dataplane | 422 | FAILED_PRECONDITION | No |
| VR-CFG-2007 | Rollback target not found | 404 | NOT_FOUND | No |
| VR-CFG-2008 | Configuration locked by another commit | 409 | ABORTED | Yes |

## 5. Subscriber

| Code | Message | HTTP | gRPC | Retryable |
|---|---|---|---|---|
| VR-SUB-3001 | Session not found | 404 | NOT_FOUND | No |
| VR-SUB-3002 | Address pool exhausted | 503 | RESOURCE_EXHAUSTED | Yes |
| VR-SUB-3003 | Authentication rejected | 401 | PERMISSION_DENIED | No |
| VR-SUB-3004 | Duplicate session | 409 | ALREADY_EXISTS | No |
| VR-SUB-3005 | Session install failed | 500 | INTERNAL | Yes |
| VR-SUB-3006 | Invalid PPPoE state transition | 409 | FAILED_PRECONDITION | No |
| VR-SUB-3007 | DHCP lease conflict | 409 | ALREADY_EXISTS | No |
| VR-SUB-3008 | Pool not found | 404 | NOT_FOUND | No |
| VR-SUB-3009 | Session limit reached | 503 | RESOURCE_EXHAUSTED | Yes |
| VR-SUB-3010 | Unsupported authentication method | 400 | INVALID_ARGUMENT | No |

## 6. NAT

| Code | Message | HTTP | gRPC | Retryable |
|---|---|---|---|---|
| VR-NAT-4001 | NAT pool exhausted | 503 | RESOURCE_EXHAUSTED | Yes |
| VR-NAT-4002 | Outside address conflict | 409 | ALREADY_EXISTS | No |
| VR-NAT-4003 | Port block exhausted | 503 | RESOURCE_EXHAUSTED | Yes |
| VR-NAT-4004 | Translation not found | 404 | NOT_FOUND | No |
| VR-NAT-4005 | Unsupported NAT mode | 400 | INVALID_ARGUMENT | No |
| VR-NAT-4006 | NAT table full | 503 | RESOURCE_EXHAUSTED | Yes |
| VR-NAT-4007 | Invalid port range | 400 | INVALID_ARGUMENT | No |
| VR-NAT-4008 | DET44 range conflict | 409 | ALREADY_EXISTS | No |

## 7. Routing

| Code | Message | HTTP | gRPC | Retryable |
|---|---|---|---|---|
| VR-RT-5001 | Route table full | 503 | RESOURCE_EXHAUSTED | Yes |
| VR-RT-5002 | Invalid prefix | 400 | INVALID_ARGUMENT | No |
| VR-RT-5003 | Next-hop unresolved | 422 | FAILED_PRECONDITION | No |
| VR-RT-5004 | FIB programming failed | 500 | INTERNAL | Yes |
| VR-RT-5005 | BGP peer not found | 404 | NOT_FOUND | No |
| VR-RT-5006 | BGP max-prefix exceeded | 409 | RESOURCE_EXHAUSTED | No |
| VR-RT-5007 | VRF not found | 404 | NOT_FOUND | No |
| VR-RT-5008 | VRF has references | 409 | FAILED_PRECONDITION | No |
| VR-RT-5101 | VRF delete blocked by references | 409 | FAILED_PRECONDITION | No |
| VR-RT-5102 | Protocol instance not found | 404 | NOT_FOUND | No |

## 8. AAA

| Code | Message | HTTP | gRPC | Retryable |
|---|---|---|---|---|
| VR-AAA-6001 | All RADIUS servers unavailable | 503 | UNAVAILABLE | Yes |
| VR-AAA-6002 | RADIUS timeout | 504 | DEADLINE_EXCEEDED | Yes |
| VR-AAA-6003 | RADIUS shared secret mismatch | 500 | INTERNAL | No |
| VR-AAA-6004 | Malformed RADIUS response | 502 | INTERNAL | Yes |
| VR-AAA-6005 | CoA rejected by session | 409 | FAILED_PRECONDITION | No |
| VR-AAA-6006 | Accounting spool full | 503 | RESOURCE_EXHAUSTED | Yes |

## 9. QoS, security, auth

| Code | Message | HTTP | gRPC | Retryable |
|---|---|---|---|---|
| VR-QOS-7001 | Policy not found | 404 | NOT_FOUND | No |
| VR-QOS-7002 | Queue allocation failed | 503 | RESOURCE_EXHAUSTED | Yes |
| VR-QOS-7003 | Rate exceeds interface capacity | 422 | INVALID_ARGUMENT | No |
| VR-QOS-7004 | Policy reference in use | 409 | FAILED_PRECONDITION | No |
| VR-SEC-8001 | ACL table full | 503 | RESOURCE_EXHAUSTED | Yes |
| VR-SEC-8002 | Invalid ACL entry | 400 | INVALID_ARGUMENT | No |
| VR-SEC-8003 | ACL shadowed entry | 422 | INVALID_ARGUMENT | No |
| VR-AUTH-9001 | Permission denied | 403 | PERMISSION_DENIED | No |
| VR-AUTH-9002 | Invalid credentials | 401 | UNAUTHENTICATED | No |
| VR-AUTH-9003 | Token expired | 401 | UNAUTHENTICATED | Yes |
| VR-AUTH-9004 | Account locked | 423 | PERMISSION_DENIED | No |
| VR-AUTH-9005 | MFA required | 401 | UNAUTHENTICATED | No |

## 10. Data, hardware, logging, dataplane

| Code | Message | HTTP | gRPC | Retryable |
|---|---|---|---|---|
| VR-DB-1001 | Database unavailable | 503 | UNAVAILABLE | Yes |
| VR-DB-1002 | Constraint violation | 409 | ALREADY_EXISTS | No |
| VR-DB-1003 | Migration failed | 500 | INTERNAL | No |
| VR-HW-1101 | Unsupported CPU architecture | 500 | FAILED_PRECONDITION | No |
| VR-HW-1102 | Insufficient hugepages | 500 | RESOURCE_EXHAUSTED | No |
| VR-HW-1103 | Unsupported NIC | 500 | FAILED_PRECONDITION | No |
| VR-HW-1104 | IOMMU not enabled | 500 | FAILED_PRECONDITION | No |
| VR-HW-1105 | Hardware inventory incomplete or unreadable | 503 | FAILED_PRECONDITION | Yes |
| VR-HW-1106 | Hardware support matrix signature or digest invalid | 500 | FAILED_PRECONDITION | No |
| VR-HW-1107 | PCI and DPDK device identity mapping is ambiguous | 500 | FAILED_PRECONDITION | No |
| VR-HW-1108 | Required DPDK/VPP runtime capability data unavailable | 503 | UNAVAILABLE | Yes |
| VR-HW-1109 | Hardware capability snapshot is stale | 503 | FAILED_PRECONDITION | Yes |
| VR-HW-1110 | Hardware support matrix is expired | 500 | FAILED_PRECONDITION | No |
| VR-HW-1111 | Hardware support matrix sequence is replayed or rolled back | 409 | ABORTED | No |
| VR-HW-1112 | Hardware support matrix contains duplicate PCI identity rows | 500 | FAILED_PRECONDITION | No |
| VR-HW-1113 | Hardware support matrix sequence state is unavailable | 503 | UNAVAILABLE | Yes |
| VR-HW-1114 | Hardware support matrix sequence was reused with a different digest | 409 | ABORTED | No |
| VR-HW-1201 | Cross-NUMA port placement | 200 | OK | N/A (warning) |
| VR-HW-1202 | PCIe link negotiated below qualified minimum | 200 | OK | N/A (warning or row-specific refusal) |
| VR-HW-1203 | NIC NUMA locality is unknown | 200 | OK | N/A (warning or row-specific refusal) |
| VR-LOG-1201 | Log pipeline loss | 200 | OK | N/A (counter) |
| VR-LOG-1202 | Audit chain verification failed | 500 | INTERNAL | No |
| VR-DP-1301 | Stale dataplane generation | 409 | ABORTED | Yes |
| VR-DP-1302 | Dataplane apply failed | 500 | INTERNAL | Yes |
| VR-DP-1303 | Dataplane object unsupported | 422 | INVALID_ARGUMENT | No |
| VR-DP-1304 | Reconciliation drift | 500 | INTERNAL | Yes |

## 11. Mapping rules

- HTTP status is derived from the error class, not the domain.
- gRPC status is derived from the same class.
- `retryable=true` means the client may retry with backoff and an idempotency key.
- Validation errors include `object_path` and `field`.
- Errors never include secrets, passwords, or full packet payloads.

## 12. Related documents

- `REST_API_SPECIFICATION.md`, `GRPC_SPECIFICATION.md`
- `../01-architecture/SYSTEM_ARCHITECTURE.md`
