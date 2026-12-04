# Architecture Decision Record Index

> Document ID: VROUTER-ADR-000 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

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

## Status definitions

- **Proposed:** under review, not binding.
- **Accepted:** binding for implementation.
- **Superseded:** replaced by a later ADR.
- **Deprecated:** no longer recommended, retained for history.

## Open decisions requiring owner input

| ID | Decision | ADR |
|---|---|---|
| A-01 | Multi-node HA | Resolved for v1 by ADR-0021: single node; multi-node HA deferred |
| A-02 | IPv6 scope: native dual-stack core + transition subset | Resolved by ADR-0022 |
| A-03 | Stateful firewall | Resolved for v1 by ADR-0023: stateless ACL only; stateful firewall deferred |
| A-04 | PTA retention values | Not an ADR; legal input |
| A-05 | 200 Gbps measurement basis | Proposed measurement baseline in `12-validation/DECISION_CLOSURE_PLAN.md`; benchmark evidence pending |
| A-06 | NIC support matrix | Exact SKU/firmware/driver qualification pending; see `12-validation/DECISION_CLOSURE_PLAN.md` |
| A-07 | ML scope | Out of v1 |
| A-08 | Database and broker stack | ADR-0015 accepted; local WAL requirement and optional broker refinement proposed in `12-validation/DECISION_CLOSURE_PLAN.md` |

## Related documents

- Each ADR in this directory
- `../11-implementation/IMPLEMENTATION_ROADMAP.md`
- `../12-validation/DOCUMENTATION_VALIDATION.md`

---

## Proposed ADR-0024

| ADR | Title | Status |
|---|---|---|
| [ADR-0024](ADR-0024.md) | Stateful Carrier-Grade Firewall Scope | Proposed; not approved |

ADR-0024 does not supersede accepted ADR-0023 until explicitly approved. The owner-confirmed 2 x 14 CPU topology is a hardware input, not an ADR decision and does not alter any accepted architecture decision.
