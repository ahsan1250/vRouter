# Architecture Decision Record Index

> Document ID: VROUTER-ADR-000 | Version: 0.2.0-draft | Status: Accepted ADRs recorded through ADR-0026; ADR-0024 remains proposed
> Phase: 4 | Last updated: 2026-12-05

| ADR | Title | Status | Date | Key decision |
|---|---|---|---|---|
| ADR-0001 | Dataplane framework | Accepted | 2026-12-03 | Hybrid: VPP + BNG plugins |
| ADR-0002 | Rust control-plane architecture | Accepted | 2026-12-03 | Sharded single-writer services, Tokio at I/O edges |
| ADR-0003 | C/C++ dataplane boundary | Accepted | 2026-12-03 | C plugins, narrow C ABI, no Rust in fast path |
| ADR-0004 | Inter-process communication | Accepted | 2026-12-03 | gRPC/protobuf over UDS; VPP binary API |
| ADR-0005 | Routing protocol architecture | Accepted | 2026-12-03 | Native Rust engines behind adapter; FRR fallback |
| ADR-0006 | RIB/FIB synchronization | Accepted | 2026-12-03 | Shadow FIB, generation tags, batched reconcile |
| ADR-0007 | Subscriber state ownership | Accepted | 2026-12-03 | Subscriber service authoritative; sharded |
| ADR-0008 | Session lookup architecture | Accepted | 2026-12-03 | Per-worker bihash; dual keys |
| ADR-0009 | NAT architecture | Accepted | 2026-12-03 | VPP NAT44 ED + DET44 + custom PBA |
| ADR-0010 | PBA allocation architecture | Accepted | 2026-12-03 | Per-outside-IP block bitmap, block logging |
| ADR-0011 | QoS/HQoS scheduling architecture | Accepted | 2026-12-03 | Custom bng-hqos plugin, 3-level hierarchy |
| ADR-0012 | Memory allocator and buffer architecture | Accepted | 2026-12-03 | DPDK mempools, hugepages, no fast-path alloc |
| ADR-0013 | NUMA and CPU isolation | Accepted | 2026-12-03 | 1:1 workers, isolcpus, local memory |
| ADR-0014 | Logging pipeline | Accepted (revised) | 2026-12-03 | Async ring -> broker abstraction -> ClickHouse |
| ADR-0015 | Database and durable buffer architecture | Accepted (revised) | 2026-12-03 | PostgreSQL + ClickHouse + broker abstraction + VictoriaMetrics |
| ADR-0016 | CLI architecture | Accepted | 2026-12-03 | Rust hierarchical CLI over gRPC |
| ADR-0017 | Web/API architecture | Accepted | 2026-12-03 | Rust axum + React/TypeScript |
| ADR-0018 | SNMP and telemetry | Accepted | 2026-12-03 | Native SNMP agent, Prometheus/gRPC/IPFIX |
| ADR-0019 | Security boundaries | Accepted | 2026-12-03 | Process isolation, least privilege, mTLS |
| ADR-0020 | Hardware offloading | Accepted | 2026-12-03 | Selective offloads that preserve semantics |
| ADR-0021 | Single-node HA posture | Accepted (revised) | 2026-12-03 | Single node v1; future HA architecture documented |
| ADR-0022 | IPv6 scope | Accepted (revised) | 2026-12-03 | Native dual-stack core; 464XLAT/NAT64/DNS64 transition subset |
| ADR-0023 | Firewall scope | Accepted (clarified) | 2026-12-03 | ACL only; no stateful firewall v1 |
| ADR-0025 | Durable log buffer and event pipeline | Accepted | 2026-12-05 | WAL mandatory; broker optional; WAL + direct ClickHouse default |
| ADR-0026 | State ownership, persistence and recovery | Accepted | 2026-12-05 | Single-node v1; binding state/failure-domain matrix; new ADR for HA |

## Status definitions

- **Proposed:** under review, not binding.
- **Accepted:** binding for implementation.
- **Superseded:** replaced by a later ADR.
- **Deprecated:** no longer recommended, retained for history.

## Open decisions requiring owner input

| ID | Decision | ADR |
|---|---|---|
| A-01 | Multi-node HA | Resolved for v1 by ADR-0021 and ADR-0026: single node; state matrix accepted; multi-node HA requires a new ADR |
| A-02 | IPv6 scope: native dual-stack core + transition subset | Resolved by ADR-0022 |
| A-03 | Stateful firewall | Resolved for v1 by ADR-0023: stateless ACL only; stateful firewall deferred |
| A-04 | PTA retention values | Not an ADR; legal input |
| A-05 | 200 Gbps measurement basis | Proposed measurement baseline in `12-validation/DECISION_CLOSURE_PLAN.md`; benchmark evidence pending |
| A-06 | NIC support matrix | Candidate manifest approved 2026-12-05; all SKUs candidate-only; reference adapters TBD by Platform; NIC-Q evidence waived W-03 |
| A-07 | ML scope | Out of v1 |
| A-08 | Database and broker stack | Resolved by ADR-0025: WAL mandatory; broker optional; WAL + direct ClickHouse default; measured comparison waived W-01 |
| A-09 | Q-30 firmware/driver/DPDK/VPP support and upgrade policy | Reclassified to G7 on 2026-12-05; G0 records approach only; policy remains open |

## Related documents

- Each ADR in this directory
- `../11-implementation/IMPLEMENTATION_ROADMAP.md`
- `../12-validation/DOCUMENTATION_VALIDATION.md`

---

## Proposed ADR-0024

| ADR | Title | Status |
|---|---|---|
| [ADR-0024](ADR-0024.md) | Stateful Carrier-Grade Firewall Scope | Proposed; not approved |

ADR-0024 does not supersede accepted ADR-0023 until explicitly approved. ADR-0025 and ADR-0026 are accepted decisions and do not change ADR-0024's proposed status. The owner-confirmed 2 x 14 CPU topology is a hardware input, not an ADR decision and does not alter any accepted architecture decision.
