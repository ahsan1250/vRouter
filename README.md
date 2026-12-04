# vRouter

**Carrier-grade software-defined vRouter / vBNG / BRAS for ISP and carrier networks.**

vRouter is a documentation-first product design for a Linux-based x86-64 appliance that brings
routing, broadband subscriber termination, CGNAT, per-subscriber QoS and network operations into
one integrated platform.

> **Project status: architecture baseline with scoped G0 hardware implementation in progress.**
> Branch `g0/hwprobe-hwcap` contains the scoped G0 hardware-discovery implementation: Rust host
> inventory, signed-matrix verification, Rust runtime reconciliation/admission logic, a read-only C
> DPDK/VPP plugin, and a generated-VAPI C transport bridge for the Rust control plane. The VPP SDK
> and bridge build is still under CI validation; no live VPP integration or physical NIC tuple is
> qualified. This is not a complete or installable vRouter product. Performance figures below are
> intended targets, not released or benchmark-proven results.

## Project at a glance

| Item | Current project position |
|---|---|
| Product | Integrated software-defined vRouter + vBNG/BRAS |
| Deployment direction | Single-node Linux userspace appliance on x86-64 |
| Dataplane design | VPP + DPDK; VPP core and all vRouter dataplane plugins in C/C++ |
| Control plane design | Entirely Rust: every vRouter control-plane service, agent, API and CLI component |
| Management design | NX-OS-inspired CLI, REST/OpenAPI, gRPC, SNMP and streaming telemetry |
| Configuration model | Candidate configuration, validation, transactional commit, rollback and reconciliation |
| Current repository contents | Product documentation and contracts plus scoped G0 Rust hwprobe/reconciliation, C DPDK/VPP plugin and VAPI transport bridge on `g0/hwprobe-hwcap` |
| Implementation status | Scoped hardware discovery and runtime-admission source implemented; pinned VPP SDK/client build, live VPP tests, NIC qualification and overall G0 acceptance remain incomplete |

## What vRouter is designed to provide

### Routing and forwarding

- IPv4 and IPv6 dual-stack forwarding.
- Static and connected routes; BGP, OSPFv2/v3 and IS-IS.
- VRF, ECMP, route policy, redistribution and BFD.
- VLAN, QinQ, LACP and high-speed Ethernet interfaces.
- A VPP/DPDK packet-processing architecture with explicit worker, queue and NUMA ownership.

### Broadband subscriber services

- PPPoE termination and PPP session lifecycle.
- IPoE subscriber access using DHCPv4, DHCPv6 and Prefix Delegation.
- RADIUS authentication, authorization and accounting.
- RADIUS CoA and Disconnect handling.
- IPv4/IPv6 address pools, subscriber state and session recovery.

### NAT and traffic policy

- NAT44/NAPT, CGNAT, Port Block Allocation (PBA) and deterministic NAT (DET44).
- Subscriber-aware QoS with upload policing and download shaping/HQoS.
- RADIUS Filter-Id-based policy profile selection.
- BGP-derived origin-AS classification as a policy input.
- v1 stateless ACLs and control-plane protection.

### Operations and observability

- Hierarchical, NX-OS-inspired command-line interface.
- REST APIs described with OpenAPI and internal gRPC/protobuf contracts.
- SNMP and streaming telemetry.
- Central configuration generations, audit events, counters, alarms and operational state.
- Documented failure handling, reconciliation, upgrade and rollback design.

## Architecture direction

The intended product uses a hybrid userspace architecture:

| Layer | Design |
|---|---|
| Host platform | Standard Linux on x86-64; no custom OS or kernel fork |
| Dataplane | VPP over DPDK; packet-processing dataplane and all custom BNG dataplane plugins in C/C++ |
| Control plane | 100% Rust for configuration, routing protocols, subscriber/session control, RADIUS/DHCP, policy management, telemetry, compliance logging, API gateway, CLI and dataplane agent |
| Dataplane programming | Rust dp-agent stages/applies/reconciles state through VPP binary API; no Rust code executes in the packet-forwarding path |
| Management | CLI, web/API services, gRPC, SNMP and telemetry |
| Persistence and analytics | PostgreSQL, ClickHouse, VictoriaMetrics and a broker abstraction, subject to deployment sizing and final decisions |

The dataplane is intended to remain independent of synchronous database, RADIUS, logging and
management operations. Subscriber, NAT, QoS and forwarding state ownership, bounded queues,
NUMA-local memory and recovery behavior are treated as architectural requirements.

## Hardware and performance targets

The current compact-appliance study uses an owner-confirmed CPU topology of **2 sockets × 14
physical cores = 28 physical cores total**. This confirms the core topology only; the exact CPU SKU,
memory population, exact NIC SKUs, PCIe layout and NIC-to-NUMA mapping remain open platform inputs.
The selected NIC vendor envelope is standard Intel and NVIDIA/Mellanox PCIe Ethernet adapters using
DPDK PMDs, across 10G/25G/40G/100G/200G/400G port-rate classes. Exact candidate SKUs and the NIC-Q-001..014
qualification plan are documented in [NIC Qualification Matrix](docs/01-architecture/NIC_QUALIFICATION_MATRIX.md).
The Rust hardware inventory, VPP binary API bridge, exact-BDF reconciliation and fail-closed admission
implementation are documented in [HWPROBE Implementation Specification](docs/01-architecture/HWPROBE_IMPLEMENTATION_SPEC.md).
The pinned VPP/DPDK engineering baseline is documented in
[VPP/DPDK Release Baseline](docs/01-architecture/VPP_DPDK_RELEASE_BASELINE.md). The signed
[Support-Matrix Envelope](docs/01-architecture/SUPPORT_MATRIX_ENVELOPE.md) defines Ed25519 verification;
no candidate SKU is promoted by the host-only probe. No SKU is
certified until its exact PCI/firmware/driver/PMD/VPP/PCIe/NUMA tuple passes qualification.

The compact-profile target under study is:

- 100,000 concurrent subscriber sessions.
- 40 Gbps ingress plus 40 Gbps egress (80 Gbps aggregate).
- Requested CPU objectives of no more than 10% sustained and 25% peak.

These are **aspirational feasibility targets**, not achieved or accepted benchmark results. The
documentation also retains a separate 100G ingress + 100G egress reference profile. The two profiles
must not be conflated; each requires its own hardware definition, traffic model and reproducible
benchmark evidence. No throughput, packet-rate or session-capacity claim is made by this repository.

## Explicit v1 boundaries

- **Single-node v1:** multi-node HA and state synchronization are deferred (ADR-0021).
- **Stateless security:** v1 scope is ACL and control-plane protection, not a stateful firewall or
  IPS/IDS (ADR-0023). A stateful-firewall proposal exists but is not approved (ADR-0024).
- **Native dual-stack:** IPv6 is a core capability; the transition subset is defined separately
  (ADR-0022).
- **No MPLS/EVPN/SRv6/GTP in v1.**
- **No custom operating system or kernel fork.**
- **No PTA/regulatory compliance claim:** retention, lawful access and related obligations require
  authoritative legal decisions and validation.

## Repository guide

Start with the [documentation index](docs/README.md) for the full document map and role-based
reading paths.

| Path | Contents |
|---|---|
| [docs/00-overview](docs/00-overview/) | Product vision, scope, requirements and glossary |
| [docs/01-architecture](docs/01-architecture/) | System, control-plane, dataplane and hardware architecture |
| [docs/02-subsystems](docs/02-subsystems/) | Routing, subscribers, RADIUS, NAT, QoS, ACL and policy designs |
| [docs/03-interfaces](docs/03-interfaces/) | API, CLI, event, OpenAPI and protobuf contracts |
| [docs/04-dataplane](docs/04-dataplane/) | Packet pipeline, memory, queues, NUMA, session lookup and FIB |
| [docs/05-performance](docs/05-performance/) | Performance requirements, CPU/memory budgets and benchmark plan |
| [docs/06-security](docs/06-security/) | Threat model, trust boundaries and security architecture |
| [docs/07-compliance](docs/07-compliance/) | CGNAT logging, audit and retention requirements |
| [docs/08-management](docs/08-management/) | CLI, web GUI, SNMP and telemetry |
| [docs/09-testing](docs/09-testing/) | Unit, integration, system, performance and failure-test strategies |
| [docs/10-decisions](docs/10-decisions/) | Architecture Decision Records |
| [docs/11-implementation](docs/11-implementation/) | Implementation blueprint, module breakdown, roadmap and gates |
| [docs/12-validation](docs/12-validation/) | Validation status, completeness, open questions and recommendations |

Useful starting documents:

- [Product vision](docs/00-overview/PRODUCT_VISION.md)
- [System scope](docs/00-overview/SYSTEM_SCOPE.md)
- [System architecture](docs/01-architecture/SYSTEM_ARCHITECTURE.md)
- [Architecture decisions](docs/10-decisions/ADR_INDEX.md)
- [Performance requirements](docs/05-performance/PERFORMANCE_REQUIREMENTS.md)
- [Benchmark plan](docs/05-performance/BENCHMARK_PLAN.md)
- [Decision closure plan](docs/12-validation/DECISION_CLOSURE_PLAN.md)
- [Open questions and owner decisions](docs/12-validation/OPEN_QUESTIONS.md)
- [Documentation validation status](docs/12-validation/DOCUMENTATION_VALIDATION.md)

## Current development gate

The owner approved a narrowly scoped G0 hardware-discovery implementation slice on 2026-12-04.
That approval does not authorize product-wide implementation completion, merging to `main`, or
bypassing the remaining gates. The implementation remains on `g0/hwprobe-hwcap` and draft PR #3.

The open-question register remains the source of truth for unresolved decisions. Q-30 is resolved
for the engineering VPP 26.10 / bundled DPDK 26.07.0 baseline only. The pinned VPP SDK/plugin and
VAPI bridge build, Rust-to-VPP live runtime test, ethtool/devlink firmware discovery, exact platform
BOM, NIC SKU/PCIe/NUMA qualification, performance feasibility and overall G0 acceptance remain open.
The 2 × 14 CPU topology and RADIUS group v1 design are recorded; they do not imply hardware qualification.

Source code now exists for this scoped hardware subsystem, but it is not yet a complete vRouter
product, installable appliance image or benchmark result.

## License

This project is licensed under the [Apache License 2.0](LICENSE).


## Multi-group RADIUS steering

Multiple named RADIUS groups are part of the intended subscriber AAA architecture. Each group owns its Authentication IP/port, Accounting IP/port and access VLAN matches for 802.1Q or QinQ outer/inner tags. Subscriber ingress attachment and VLAN metadata select the group before authentication; the session retains that group for accounting. All groups share the global QoS/HQoS Filter-Id profile registry. See [RADIUS Group Steering](docs/02-subsystems/RADIUS_GROUP_STEERING.md). This remains a design baseline, not implemented functionality.
