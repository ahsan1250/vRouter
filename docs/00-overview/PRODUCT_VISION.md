# Product Vision

> Document ID: VROUTER-OV-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03 | Owner: Principal Systems Architect

## 1. Product statement

**vRouter** is a carrier-grade, software-defined vRouter / vBNG / BRAS platform that runs on standard
Linux on commodity x86-64 servers. It combines high-performance packet forwarding, PPPoE and IPoE
subscriber termination, RADIUS-based policy, carrier-grade NAT (CGNAT), hierarchical QoS, and a
unified NX-OS-inspired management surface in one product.

The product is delivered as an appliance image plus a supervised set of userspace processes. It is
not a Linux distribution fork and does not replace the kernel. The kernel provides hardware,
drivers, filesystems, and supervision; the dataplane owns the forwarding NICs through DPDK/VPP.

## 2. Problem being solved

ISPs and regional carriers need BNG/BRAS functions at 100K-subscriber scale without proprietary
hardware lock-in. Existing options force a choice between:

- proprietary chassis with high cost and slow feature delivery;
- Linux routing stacks that cannot sustain 100G+ forwarding with per-subscriber QoS;
- disaggregated open-source components that require deep integration work and have no unified
  configuration, telemetry, or compliance model.

vRouter closes that gap with one coherent product: one configuration model, one state model, one
observability model, and one support boundary.

## 3. Target customers and personas

| Persona | Primary needs |
|---|---|
| ISP network architect | Predictable 100G+ forwarding, BGP/OSPF/IS-IS, VRF, ECMP, fast convergence |
| Access network engineer | PPPoE/IPoE termination, RADIUS/CoA, address pools, per-subscriber QoS |
| Security/compliance officer | CGNAT traceability, tamper-evident audit, lawful retention controls |
| NOC operator | CLI and web visibility, alarms, session troubleshooting, safe changes |
| Platform engineer | Reproducible deployment, upgrades, rollback, hardware compatibility |
| Developer/integrator | Stable gRPC/REST contracts, event streams, test harnesses |

## 4. Product pillars

1. **One product, one model.** Routing, subscribers, NAT, QoS, and management share a single
   configuration schema, state ownership model, and audit trail.
2. **Dataplane discipline.** No packet copies, allocations, locks, or cross-NUMA access in the fast
   path. Every stage has an owner, counters, and a failure policy.
3. **Subscriber scale as a first-class constraint.** 100,000 concurrent sessions is a design input,
   not a tuning exercise. Memory, lookup, timers, and logging are sized for it.
4. **Operational safety.** Candidate configuration, validation, commit, rollback, and per-command
   authorization. No management action writes dataplane state directly.
5. **Traceability.** Every CGNAT and session event can be correlated from subscriber identity to
   outside IP/port and back, with integrity verification.
6. **Honest performance.** Targets are stated with measurement methods. No figure is called
   "achieved" without a reproducible benchmark on named hardware.

## 5. What the product is not

- Not a stateful firewall, IPS/IDS, or UTM appliance in v1. "Firewall" in the repository description
  is interpreted as dataplane ACL and control-plane protection; see `SYSTEM_SCOPE.md` A-03.
- Not a multi-node HA cluster in v1. Single-node process-level reliability is in scope; inter-node
  state synchronization is not (A-01).
- Not a custom operating system or kernel fork.
- Not a cloud-native Kubernetes dataplane. Containers may host management services only.
- Not an ML-driven forwarding system. ML is an optional offline/sidecar capability (A-07).

## 6. Design principles

| ID | Principle | Consequence |
|---|---|---|
| P-01 | Single writer per state object | No distributed locks in the control plane; sharded ownership |
| P-02 | Dataplane state is derived, never authoritative | Control plane can rebuild VPP state after restart |
| P-03 | Fast path never blocks on I/O | Logging, accounting, and telemetry are asynchronous |
| P-04 | Every interface is versioned and typed | Protobuf for internal, OpenAPI for external |
| P-05 | Failure is a designed path | Every service has restart, drain, and reconciliation behavior |
| P-06 | Measure before claiming | Benchmark plan is part of the architecture |
| P-07 | Least privilege by process | Dataplane, control plane, web, and database run separately |
| P-08 | Configuration is declarative and transactional | Candidate to validate to commit to reconcile |

## 7. Success definition

The product is successful when, on approved hardware and with the published benchmark plan:

- 100,000 dual-stack subscriber sessions remain stable for 72 hours with accounting and CoA;
- forwarding meets the acceptance matrix in `05-performance/PERFORMANCE_REQUIREMENTS.md`;
- every CGNAT allocation is traceable within the documented query latency;
- a failed control-plane process recovers without dropping established subscriber traffic;
- an operator can stage, validate, commit, and roll back a multi-service change atomically.

These are acceptance targets, not current results.

## 8. Assumptions requiring owner confirmation

A-01 single-node scope, A-02 IPv6 transition scope, A-03 firewall scope, A-04 PTA jurisdiction,
A-05 200 Gbps measurement basis, A-06 NIC support matrix, A-07 ML out of scope, A-08 bundled
database stack. Each assumption is recorded in `SYSTEM_SCOPE.md` and, where architectural, in an ADR.

## 9. Related documents

- `PRODUCT_REQUIREMENTS.md` - numbered requirements and acceptance criteria
- `SYSTEM_SCOPE.md` - boundaries, standards, assumptions
- `GLOSSARY.md` - terminology
- `../01-architecture/SYSTEM_ARCHITECTURE.md` - architecture baseline
