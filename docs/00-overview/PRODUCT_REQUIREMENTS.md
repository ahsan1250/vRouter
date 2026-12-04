# Product Requirements

> Document ID: VROUTER-OV-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

Requirements use MUST / SHOULD / MAY. Acceptance criteria are verifiable by the test strategy in
`09-testing/`. Performance numbers are targets until measured per `05-performance/BENCHMARK_PLAN.md`.

## 1. Functional requirements

### Platform and dataplane

| ID | Requirement | Priority | Acceptance criterion |
|---|---|---|---|
| FR-001 | Forward IPv4 and IPv6 at line rate on qualified Intel and NVIDIA/Mellanox DPDK Ethernet adapters | MUST | Benchmark matrix passes on the exact approved NIC/SKU/port-rate combination |
| FR-008 | Support standard PCIe Intel and NVIDIA/Mellanox DPDK NIC port-rate classes of 10G, 25G, 40G, 100G, 200G and 400G | MUST | Rust hwprobe reports exact PCI identity/SKU, per-port advertised and negotiated modes, PMD/driver/firmware tuple, PCIe/NUMA/queues/offloads and exact qualification status; each SKU/tuple passes NIC-Q-001..014 before it can be marked supported |
| FR-002 | Support VLAN (802.1Q) and QinQ (802.1ad) access | MUST | Tagged and double-tagged frames forwarded with correct rewrite |
| FR-003 | Support jumbo frames up to 9000 bytes on configured interfaces | MUST | 9000-byte traffic forwards without fragmentation or drop |
| FR-004 | Use RSS to distribute flows across workers | MUST | Per-queue counters show balanced distribution for IMIX |
| FR-005 | Recover dataplane state from control plane after restart | MUST | 100K sessions and 1M routes reconcile without traffic-affecting config loss |
| FR-006 | Expose per-stage packet counters | MUST | Every pipeline stage has RX/drop/error counters in telemetry |
| FR-007 | Support 100K concurrent PPPoE/IPoE sessions | MUST | 72-hour soak with 100K sessions and continuous churn |

### Routing

| ID | Requirement | Priority | Acceptance criterion |
|---|---|---|---|
| FR-101 | IPv4/IPv6 static and connected routes | MUST | Routes installed in FIB and visible in CLI/REST |
| FR-102 | BGP-4 with IPv4/IPv6 address families | MUST | Session established, prefixes exchanged, policy applied |
| FR-103 | OSPFv2 and OSPFv3 | MUST | Adjacency, LSDB, SPF, and redistribution verified |
| FR-104 | IS-IS for IPv4/IPv6 | MUST | Level-1/2 adjacency and SPF verified |
| FR-105 | BFD for BGP/OSPF/IS-IS | MUST | Sub-second failure detection triggers reconvergence |
| FR-106 | ECMP up to 64 next-hops per prefix | MUST | Hash distribution and failover verified |
| FR-107 | VRF with independent RIB/FIB | MUST | Overlapping prefixes in two VRFs remain isolated |
| FR-108 | Route redistribution, prefix lists, route maps, admin distance | MUST | Policy tests show expected permit/deny and attribute changes |
| FR-109 | Graceful restart for BGP | SHOULD | Forwarding preserved during control-plane restart |
| FR-110 | Route convergence target for 10K prefixes | MUST | Measured convergence meets the performance matrix |

### Subscriber management

| ID | Requirement | Priority | Acceptance criterion |
|---|---|---|---|
| FR-201 | PPPoE discovery and session lifecycle | MUST | PADI/PADO/PADR/PADS state machine passes conformance tests |
| FR-202 | LCP, PAP, CHAP, IPCP, IPv6CP | MUST | Successful and failed negotiations produce correct states |
| FR-203 | RADIUS authentication, authorization, accounting | MUST | Access-Request/Accept/Reject and Accounting Start/Interim/Stop verified |
| FR-204 | RADIUS CoA and Disconnect-Message | MUST | Live policy change and forced disconnect within target latency |
| FR-205 | IPoE via DHCPv4, DHCPv6, and IPv6 PD | MUST | Address and prefix leases installed and released correctly |
| FR-206 | Address pool management with reservations and exhaustion handling | MUST | Pool exhaustion produces defined error and log, no silent overlap |
| FR-207 | Duplicate session detection and policy | MUST | Second login follows configured reject/replace policy |
| FR-208 | Per-subscriber QoS policy from RADIUS | MUST | Rate limits and classes applied at session activation |
| FR-209 | Idle and session timers | MUST | Idle sessions terminate per policy; active sessions are not |
| FR-210 | Session recovery after control-plane restart | MUST | Established sessions survive; accounting continuity preserved |
| FR-211 | 100K sessions with bounded memory | MUST | Memory budget in `05-performance/MEMORY_BUDGET.md` met |

### NAT and CGNAT

| ID | Requirement | Priority | Acceptance criterion |
|---|---|---|---|
| FR-301 | NAT44 basic and NAPT | MUST | RFC 4787/5382/5508 behavioral tests pass |
| FR-302 | CGNAT with shared 100.64/10 or public pools | MUST | Subscriber traffic translated; return traffic correct |
| FR-303 | PBA with configurable block size | MUST | Block allocation/release logged; no port overlap |
| FR-304 | DET44 deterministic mapping | MUST | Mapping reproducible from tuple; RFC 7422 tests pass |
| FR-305 | Static/network-specific mappings (NET44) | MUST | 1:1 and subnet mappings survive restart |
| FR-306 | Port exhaustion handling and alarms | MUST | Defined drop behavior and alarm raised at threshold |
| FR-307 | NAT session timeouts per protocol | MUST | TCP/UDP/ICMP timeouts match configuration |
| FR-308 | NAT logging without blocking forwarding | MUST | Log pipeline outage causes zero forwarding drops; loss counted |

### QoS

| ID | Requirement | Priority | Acceptance criterion |
|---|---|---|---|
| FR-401 | Ingress policing (srTCM/trTCM) | MUST | Conform/exceed behavior measured at configured rates |
| FR-402 | Egress shaping per subscriber | MUST | Output rate within tolerance of CIR/PIR |
| FR-403 | Hierarchical QoS with parent/child policies | MUST | Parent limit constrains aggregate child traffic |
| FR-404 | DSCP and PCP classification | MUST | Correct queue selection verified per class |
| FR-405 | Strict priority and weighted scheduling | MUST | Latency and bandwidth ratios match configuration |
| FR-406 | Per-policy statistics and drop counters | MUST | Counters exposed via CLI, REST, SNMP, telemetry |
| FR-407 | Atomic policy update at runtime | MUST | No packet loss or partial policy state during CoA change |

### Security and management

| ID | Requirement | Priority | Acceptance criterion |
|---|---|---|---|
| FR-501 | RBAC for CLI, REST, and gRPC | MUST | Unauthorized command returns denied and is audited |
| FR-502 | mTLS between management clients and API | MUST | Plaintext management access rejected |
| FR-503 | Dataplane ACL with permit/deny and counters | MUST | ACL tests pass in both directions and VRFs |
| FR-504 | Control-plane rate limiting and protection | MUST | Flood test does not starve routing or subscriber services |
| FR-505 | Candidate/running/startup config with commit and rollback | MUST | Multi-service change commits atomically or not at all |
| FR-506 | Audit log with integrity chain | MUST | Tamper detection test fails verification as expected |
| FR-507 | CLI with context help, completion, and validation | MUST | Command coverage matrix passes |
| FR-508 | REST API per OpenAPI 3.1 | MUST | Contract tests validate requests/responses |
| FR-509 | SNMPv2c/v3 with required MIBs | MUST | Walk and trap tests pass |
| FR-510 | Streaming telemetry | MUST | Counters stream at configured interval without forwarding impact |
| FR-511 | NTP synchronization and UTC timestamps | MUST | Log timestamps monotonic and within tolerance |

### Compliance

| ID | Requirement | Priority | Acceptance criterion |
|---|---|---|---|
| FR-601 | Log session login/logout with required fields | MUST | Field-completeness test against schema |
| FR-602 | Log NAT/PBA allocation with required fields | MUST | Every allocation resolvable to subscriber |
| FR-603 | Query by subscriber, inside IP, outside IP/port, time range | MUST | Query latency target met at 100K sessions |
| FR-604 | Retention policy is configurable and enforced | MUST | Expired records removed; policy change audited |
| FR-605 | Log integrity verification | MUST | Hash-chain verification detects modification |
| FR-606 | Export in documented formats | MUST | CSV/JSON export validates against schema |

## 2. Non-functional requirements

| ID | Requirement | Target | Verification |
|---|---|---|---|
| NFR-201 | Aggregate forwarding throughput | 200 Gbps bidirectional IMIX 1:1 (100G in + 100G out) | Benchmark plan |
| NFR-202 | 64-byte forwarding | 100 Gbps per port per direction (148.8 Mpps/port); hardware-dependent, not guaranteed; aggregate measured separately | Benchmark plan |
| NFR-203 | Packet loss at 50% load | <= 0.001% | 24-hour test |
| NFR-204 | Latency at 50% load | p99 <= 100 us, p99.9 <= 250 us | Benchmark plan |
| NFR-205 | Jitter | p99 <= 50 us | Benchmark plan |
| NFR-206 | Session establishment rate | >= 2,000/s | Session churn test |
| NFR-207 | Session teardown rate | >= 5,000/s | Session churn test |
| NFR-208 | 100K session ramp | <= 60 s | Scale test |
| NFR-209 | Control-plane restart | <= 5 s to reconcile; no established session loss | Failure test |
| NFR-210 | Dataplane worker restart | <= 2 s; traffic redistributed | Failure test |
| NFR-211 | Configuration commit | <= 10 s for 10K-object change | System test |
| NFR-212 | Memory at 100K sessions + 1M routes + 1M NAT | <= 64 GB | Memory budget test |
| NFR-213 | Dataplane CPU at 70% load | <= 70% of worker cores | Benchmark plan |
| NFR-214 | Management API availability | 99.9% single node | 30-day soak |
| NFR-215 | Log delivery | At-least-once; zero forwarding impact; loss counter | Failure injection |
| NFR-216 | Security | No critical/high vulnerability at release | Security test plan |
| NFR-217 | Upgrade | A/B image; rollback <= 10 minutes (provisional until mechanism and session impact validated) | Upgrade test |
| NFR-218 | Time to first packet after boot | <= 120 s | Boot test |

## 3. Explicit non-requirements

- No stateful firewall, IPS, or application identification in v1.
- No multi-node HA or hitless dataplane upgrade in v1.
- No MPLS, EVPN, SRv6, or GTP.
- No ML/AI dependency in the forwarding path or control loop in v1.
- No promise of 200 Gbps at 64-byte packets without measurement; the 64-byte target is separate.
- No claim of regulatory compliance until legal approval of the PTA specification.


## 4. Supplemental compact-appliance target (draft; not canonical NFR)

The owner has confirmed the CPU topology as 28 physical cores total, arranged as 2 sockets x 14
physical cores each. The compact-profile workload target is 100K concurrent PPPoE/IPoE sessions and
40 Gbps ingress + 40 Gbps egress (80 Gbps aggregate). Requested CPU objectives are <=10% sustained
(2.8 core-equivalents) and <=25% peak (7 core-equivalents).

These values are a draft feasibility target only. They do not replace NFR-201/NFR-202, which describe
the separate 100G + 100G reference profile. Exact CPU SKU, RAM, NIC/PCIe/NUMA topology and full-feature
benchmark evidence remain open. Do not treat this addendum as an approved product requirement or
claim the target has been achieved. Canonical requirement IDs and acceptance criteria will be assigned
only after product approval and benchmark-model reconciliation.


### Multi-group RADIUS steering (proposed additions)

| FR-213 | Support multiple named RADIUS groups, each with independent authentication IP/port and accounting IP/port | MUST | Auth and accounting requests use the configured endpoint for the selected group |
| FR-214 | Bind one or more 802.1Q VLAN matches to a named RADIUS group | MUST | Subscriber authentication is routed by access attachment and VLAN |
| FR-215 | Support QinQ outer-S-VLAN and inner-C-VLAN group matching | MUST | Exact outer/inner tag tuple selects the expected group |
| FR-216 | Reject ambiguous or missing RADIUS group mappings without silent default routing | MUST | Commit-time conflict test and no-match auth test pass |
| FR-217 | Pin the selected RADIUS group to each subscriber session for accounting continuity | MUST | Start/Interim/Stop remain on the originally selected group's accounting endpoint |
| FR-218 | Keep QoS/HQoS Filter-Id profiles global across all RADIUS groups | MUST | Identical Filter-Id resolves to the same canonical profile regardless of group |

These rows are proposed requirements pending traceability-matrix and owner review.
