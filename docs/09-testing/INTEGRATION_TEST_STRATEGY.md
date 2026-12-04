# Integration Test Strategy

> Document ID: VROUTER-TS-002 | Version: 0.1.1-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-05

## 1. Scope

Integration tests exercise two or more real components together: service-to-service gRPC, service-to-DPI,
DPI-to-VPP, protocol peers, RADIUS/DHCP servers, and databases. No mocks for the component under test.

## 2. Test environments

| Environment | Components | Use |
|---|---|---|
| `lab-vm` | All Rust services + VPP in a VM with virtio | Fast functional tests |
| `lab-hw` | Reference server with 2x100G | Dataplane, performance |
| `lab-net` | lab-hw + routers, RADIUS, DHCP, traffic generator | End-to-end |
| `ci` | Rust services + fake VPP API + PostgreSQL | Contract and state tests |

The fake VPP API is used only in CI for API encoding tests; dataplane behavior is tested on real VPP.

## 3. Contract tests

| Contract | Producer | Consumer | Test |
|---|---|---|---|
| `ConfigService` | config | API, managers | Request/response schema, error codes |
| `SubscriberService` (`List`, `ListSessions`, `Get`) | subscriber | API, telemetry | Pagination; `ListSessions` filters (type, interface, VLAN/QinQ, radius_group, state, username, ip, client_mac, dual_stack); lifecycle |
| `RoutingService` | routing | API, telemetry | RIB/FIB views, peer operations |
| `NatService` | policy | API, log | Bindings, utilization, errors |
| `QosService` | policy | API, telemetry | Policy CRUD, stats |
| `DataplaneService` | managers | dp-agent | Idempotency, generation, rollback |
| Events | all | telemetry/log | Schema, ordering per subject, dedup |

Contract tests run on every build and fail on breaking changes.

## 4. Protocol integration

| Protocol | Peer/tool | Cases |
|---|---|---|
| PPPoE | `pppoe-client`, Scapy | Discovery, LCP, PAP/CHAP, IPCP, IPv6CP, PADT |
| DHCPv4/v6 | Kea/ISC DHCP, Scapy | Discover/Offer/Request/Ack, renew, release, PD |
| RADIUS | FreeRADIUS + at least 2 commercial implementations | Accept/Reject/Challenge, accounting, CoA, DM, failover |
| BGP | BIRD/FRR/GoBGP | eBGP/iBGP, IPv4/IPv6, policy, GR, max-prefix |
| OSPF | FRR/BIRD | Adjacency, areas, redistribution, authentication |
| IS-IS | FRR | L1/L2, IPv4/IPv6, authentication |
| BFD | FRR | Up/down, timers, echo |
| SNMP | Net-SNMP | v2c/v3 walk, getbulk, traps |
| NAT | TRex/Scapy | NAT44, PBA, DET44, hairpin, fragments |

### 4.1 RADIUS interoperability matrix

Maintain a vendor/version matrix. A release is not accepted on FreeRADIUS alone.

| Vendor | Product/version | Auth | Accounting | CoA | DM | Failover | Result |
|---|---|---|---|---|---|---|---|
| FreeRADIUS | Current stable | Required | Required | Required | Required | Required | Baseline |
| Commercial A | Version under test | Required | Required | Required | Required | Required | Record |
| Commercial B | Version under test | Required | Required | Required | Required | Required | Record |

Each row records the exact product version, dictionary version, attribute set, and any vendor-specific
behavior. The matrix is attached to the G3 acceptance record.

## 5. State and persistence tests

- Config commit/rollback across all managers.
- Session checkpoint and restore after process restart.
- NAT binding checkpoint and restore.
- Lease database recovery after PostgreSQL restart.
- Audit chain continuity across restart.
- Log pipeline replay after broker restart.

## 6. Failure-oriented integration

- Kill each service; verify peers reconnect and state reconciles.
- Stop RADIUS; verify retry/failover and existing sessions.
- Stop PostgreSQL; verify degraded mode and spool.
- Stop log collector; verify ring drop and loss counter.
- Restart VPP; verify session/FIB/NAT restoration.

Detailed failure tests are in `FAILURE_TEST_STRATEGY.md`.

## 7. Test data

- Deterministic subscriber database with 1K/10K/100K entries.
- Route fixtures for 1K/10K/1M prefixes.
- NAT fixtures for 1K/100K/4M mappings.
- Config fixtures for each feature and invalid combinations.
- PCAP fixtures for protocol conformance.

## 8. CI gates

- Contract tests pass.
- Protocol integration suite passes in `lab-vm` for every PR.
- `lab-hw` suite runs nightly and before release.
- No flaky tests: a flaky test is quarantined and fixed within one sprint.

## 9. Related documents

- `UNIT_TEST_STRATEGY.md`, `SYSTEM_TEST_STRATEGY.md`, `FAILURE_TEST_STRATEGY.md`
- `../03-interfaces/SERVICE_CONTRACTS.md`
