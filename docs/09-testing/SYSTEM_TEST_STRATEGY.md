# System Test Strategy

> Document ID: VROUTER-TS-003 | Version: 0.1.1-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-05

## 1. Scope

End-to-end validation of the appliance as a product: subscriber lifecycle, routing, NAT, QoS, management,
compliance, upgrade, and security, on real hardware with real peers.

## 2. Reference topology

```mermaid
flowchart LR
  subgraph Access
    C1[PPPoE CPE 1..N]
    C2[IPoE CPE 1..N]
  end
  C1 --> SW1[Access switch]
  C2 --> SW1
  SW1 -->|QinQ| DUT[vRouter]
  DUT -->|100G| R1[Upstream router]
  R1 --> NET[Internet / test prefixes]
  DUT --> RAD[FreeRADIUS]
  DUT --> DHCP[Kea DHCP]
  DUT --> NMS[SNMP / telemetry]
  DUT --> DB[(PostgreSQL / ClickHouse)]
```

## 3. Test suites

| Suite | Coverage | Pass criterion |
|---|---|---|
| S-01 Boot | Cold boot, first packet | <= 120 s, all services ready |
| S-02 PPPoE | Discovery, auth, IPCP, IPv6CP, teardown | 100% conformance |
| S-03 IPoE | DHCPv4/v6, PD, renew, release | 100% conformance |
| S-04 Dual stack | IPv4+IPv6 session, per-family accounting | Correct counters and logs |
| S-05 RADIUS | Auth, accounting, CoA, DM, failover on FreeRADIUS + 2 commercial | All scenarios pass; vendor/version matrix attached |
| S-06 Routing | Static, BGP, OSPF, IS-IS, ECMP, VRF | Routes correct, convergence met |
| S-07 NAT44 | Basic, NAPT, hairpin, fragments | RFC behavior tests pass |
| S-08 CGNAT | PBA, DET44, exhaustion, logging | Traceability 100% |
| S-09 QoS | Policing, shaping, HQoS, CoA | Rates within tolerance |
| S-10 ACL | Permit/deny, CoPP, uRPF, snooping | Security tests pass |
| S-11 Management | CLI, REST, gRPC, SNMP, Web UI | Command/API coverage |
| S-12 Config | Candidate, commit, rollback, diff | Atomic, audited |
| S-13 Compliance | Log fields, lookup, export, retention | Schema and query targets |
| S-14 Upgrade | A/B upgrade, rollback | <= 10 min, no config loss |
| S-15 HA posture | Process restart, dataplane restart | Targets met |
| S-16 Soak | 72 h at 100K sessions | No leak, no unexplained drop |

## 4. Subscriber lifecycle scenarios

1. Successful PPPoE login with IPv4 only.
2. Successful PPPoE login with IPv4+IPv6.
3. PAP failure, CHAP failure, RADIUS reject.
4. RADIUS timeout and failover.
5. Address pool exhaustion.
6. Duplicate login with reject/replace/allow.
7. Idle timeout and session timeout.
8. CoA QoS change mid-session.
9. CoA disconnect.
10. PADT from CPE and from vRouter.
11. Link down and recovery.
12. Control-plane restart with 100K sessions.
13. Dataplane restart with 100K sessions.
14. Session visibility: `GET /subscribers/sessions` returns the same state, VLAN/QinQ and pinned
    RADIUS group as `GET /subscribers/{id}` for the same session, including filtered queries.

Each scenario verifies dataplane counters, session state, accounting records, and compliance logs.

## 5. NAT/CGNAT scenarios

- 1:1 static mapping and subnet mapping.
- NAPT with TCP/UDP/ICMP.
- PBA block allocation, release, reuse, exhaustion.
- DET44 reproducibility across restart.
- Hairpin and ICMP error translation.
- Fragment handling and overlap rejection.
- Log lookup: outside tuple to subscriber at time T.
- Log pipeline outage and loss accounting.

## 6. QoS scenarios

- Ingress policing conform/exceed.
- Egress shaping at 1M/100M/1G/10G.
- HQoS parent limit with child oversubscription.
- Strict priority latency under congestion.
- WFQ bandwidth ratios.
- CoA policy swap with zero loss.
- 100K hierarchies with 4 classes.

## 7. Management and compliance scenarios

- CLI command coverage matrix.
- REST contract tests for every endpoint.
- gRPC streaming reconnect and resume.
- SNMP walk/trap for all MIB groups.
- RBAC for each role and command.
- Audit query and chain verification.
- Retention change, legal hold, deletion audit.
- Export CSV/JSON/Parquet with manifest.

## 8. Release gates

- All S-suites pass on reference hardware.
- No open critical/high security finding.
- Performance matrix pass or approved waiver.
- Upgrade and rollback pass.
- Documentation updated for changed behavior.
- Benchmark record attached.

## 9. Related documents

- `INTEGRATION_TEST_STRATEGY.md`, `PERFORMANCE_TEST_STRATEGY.md`, `FAILURE_TEST_STRATEGY.md`
- `../05-performance/BENCHMARK_PLAN.md`
- `../06-security/SECURITY_TEST_PLAN.md`
