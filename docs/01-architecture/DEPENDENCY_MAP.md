# Dependency Map

> Document ID: VROUTER-AR-006 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Service dependency graph

```mermaid
flowchart LR
  API[vrouter-api] --> CFG[vrouter-config]
  API --> RT[vrouter-routing]
  API --> SUB[vrouter-subscriber]
  API --> POL[vrouter-policy]
  API --> TEL[vrouter-telemetry]
  API --> LOG[vrouter-log]

  CFG --> PG[(PostgreSQL)]
  CFG --> RT
  CFG --> SUB
  CFG --> POL

  RT --> DPI[dp-agent]
  SUB --> DPI
  POL --> DPI
  TEL --> DPI
  DPI --> VPP[vrouter-dp]

  RT --> BGP[BGP peers]
  RT --> OSPF[OSPF peers]
  RT --> ISIS[IS-IS peers]
  SUB --> RADIUS[RADIUS]
  SUB --> DHCP[DHCP]
  SUB --> PG
  POL --> PG
  LOG --> RP[(Broker)]
  RP --> CH[(ClickHouse)]
  TEL --> VM[(VictoriaMetrics)]
  TEL --> SNMP[SNMP manager]
```

## 2. Dependency classification

| Dependency | Type | Critical | Failure mode | Mitigation |
|---|---|---|---|---|
| `vrouter-dp` | Process | Yes | Forwarding outage | systemd restart, reconciliation |
| PostgreSQL | External service | Yes for writes, no for forwarding | Config/accounting writes fail | Local checkpoint, bounded spool, degraded mode |
| Broker (Redpanda candidate) | External service | No | Compliance logs buffer or drop | Disk spool, loss counters, alarm |
| ClickHouse | External service | No | Queries unavailable | Broker retention, replay |
| VictoriaMetrics | External service | No | Metrics unavailable | Local buffer, scrape retry |
| RADIUS | External | Yes for new sessions | New auth fails, existing sessions continue | Retry, failover, dead-server detection |
| DHCP | External | Yes for IPoE | New IPoE sessions fail | Relay retry, local pool fallback if configured |
| BGP/OSPF/IS-IS peer | External | No | Route withdrawal/convergence | BFD, graceful restart, static fallback |
| NTP | External | No | Timestamp drift | Local clock holdover, alarm |
| DNS64 (for 464XLAT) | External | No for existing flows | New NAT64 flows fail | Cache, multiple resolvers |

## 3. Startup order

Hardware discovery has a host-only preflight phase and a VPP-runtime phase. The same Rust
`vrouter-hwprobe` binary runs in two systemd modes so NIC admission is decided before forwarding.

| Order | Unit | Waits for | Readiness signal |
|---:|---|---|---|
| 1 | `vrouter-hwprobe-preflight` | kernel sysfs/netlink, signed support matrix | Host PCI/CPU/NUMA snapshot; only exact preflight-approved NICs listed |
| 2 | `vrouter-dp` | hugepages, IOMMU, host preflight | VPP API/plugin available; forwarding admission held |
| 3 | `vrouter-hwprobe` runtime phase | VPP binary API socket and `vrouter-hwcap` plugin | Exact DPDK runtime tuple validated; final hwcaps snapshot published |
| 4 | `vrouter-dp` ready | runtime hardware admission | Only supported ports enabled; stats/API ready |
| 5 | `postgresql` | storage | `pg_isready` |
| 6 | `vrouter-config` | hardware-ready `vrouter-dp`, PostgreSQL | config loaded, generation N |
| 7 | `vrouter-routing` | `vrouter-config` | RIB initialized, FIB reconciled |
| 8 | `vrouter-subscriber` | `vrouter-config` | pools loaded, sessions restored |
| 9 | `vrouter-policy` | `vrouter-config` | policy objects loaded, NAT reconciled |
| 10 | `redpanda`, `clickhouse`, `victoriametrics` | storage | service-specific health |
| 11 | `vrouter-telemetry` | `vrouter-dp`, metrics backends | counters flowing |
| 12 | `vrouter-log` | broker, ClickHouse | consumer lag within bound |
| 13 | `vrouter-api` | all critical services | health gate passes |

The preflight phase is read-only and cannot bind or configure a NIC. The runtime phase reads DPDK
capabilities through VPP; it never starts a second DPDK EAL against VPP-owned devices. Candidate,
unvalidated and unsupported adapters are excluded from production dataplane attach.

## 4. Runtime call matrix

| Caller | Callee | Protocol | Timeout | Retry |
|---|---|---|---|---|
| CLI/Web | `vrouter-api` | HTTPS/JSON | 30 s | No (user retry) |
| External gRPC | `vrouter-api` | gRPC/TLS | 30 s | Idempotent only |
| `vrouter-api` | Config | gRPC/UDS | 10 s | Idempotent only |
| `vrouter-api` | Subscriber | gRPC/UDS | 10 s | Read-only retry |
| `vrouter-api` | Routing | gRPC/UDS | 10 s | Read-only retry |
| `vrouter-api` | Policy | gRPC/UDS | 10 s | Read-only retry |
| Config | Managers | gRPC/UDS | 30 s | No (transaction abort) |
| Managers | `dp-agent` | gRPC/UDS | 10 s | Idempotent stage/apply |
| `dp-agent` | VPP | binary API | 5 s | Reconnect + resync |
| `vrouter-hwprobe` | `vrouter-dp` / `vrouter-hwcap` | VPP binary API | 5 s | Retry bounded; fail closed |
| Subscriber | RADIUS | UDP/TLS | 3 s per try, 3 tries | Yes, with duplicate detection |
| Subscriber | PostgreSQL | SQL/TLS | 5 s | Idempotent writes |
| Log | Broker | Kafka protocol | 5 s | Yes, at-least-once |
| Telemetry | VPP stats | shared memory | 1 s poll | Yes |
| Telemetry | VictoriaMetrics | HTTP | 5 s | Yes |

## 5. Circular dependency policy

No circular runtime dependency is permitted. The following apparent cycles are resolved by direction:

- `vrouter-config` validates with managers, but managers do not call back into config during a commit.
  Validation is a request/response RPC with no re-entrancy.
- `vrouter-api` reads from managers, but managers publish events asynchronously; the API does not block
  on events.
- `vrouter-telemetry` reads dataplane counters, and the dataplane exports logs to `vrouter-log`; these
  are separate one-way channels.
- Hardware admission is a bounded **startup-only readiness handshake**, not a steady-state service cycle: host preflight -> VPP starts in management-only mode -> `vrouter-hwcap` returns DPDK facts -> Rust `vrouter-hwprobe` verifies the signed tuple -> one admission result enables qualified ports. The VPP API remains available while forwarding is held; no subscriber packets pass before admission. Timeout or mismatch fails closed, and no runtime manager callback is introduced.

Any proposed cycle must be documented in an ADR with a deadlock analysis and a timeout strategy.

## 6. Build and release dependencies

| Dependency | Version policy | License | Risk |
|---|---|---|---|
| VPP | Pinned minor per release, ABI check | Apache-2.0 | Plugin ABI changes |
| DPDK | Pinned with VPP | BSD-3-Clause | NIC driver compatibility |
| Rust toolchain | Pinned stable, 6-month cadence | MIT/Apache-2.0 | MSRV policy |
| Tokio | Pinned minor | MIT | Runtime behavior changes |
| Tonic/prost | Pinned minor | MIT/Apache-2.0 | Protobuf compatibility |
| PostgreSQL | Major pinned | PostgreSQL License | Migration |
| ClickHouse | LTS pinned | Apache-2.0 | Query compatibility |
| Broker (Redpanda candidate) | Pinned | License review required | License terms |
| VictoriaMetrics | Pinned | Apache-2.0 | Metrics compatibility |

Redpanda's license must be reviewed before distribution; if unacceptable, Kafka or a self-managed
durable log is substituted behind the same interface.

## 7. Related documents

- `SYSTEM_ARCHITECTURE.md`
- `PROCESS_ARCHITECTURE.md`
- `../03-interfaces/SERVICE_CONTRACTS.md`
- `../10-decisions/ADR-0004.md`, `ADR-0015.md`


## RADIUS group dependency and selection

`vrouter-subscriber` depends on the committed RADIUS group table. The table maps access attachment plus 802.1Q/QinQ VLAN tuple to one named group; each group owns auth and accounting endpoint IP/port settings. A missing or ambiguous match blocks new authentication. Existing sessions retain their selected group for accounting continuity. QoS/HQoS profile resolution is a separate dependency on the global Filter-Id registry, not on the RADIUS group.
