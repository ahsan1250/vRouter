# vRouter Documentation

> Version: 0.4.0 | Status: Design baseline for review; G0 passed with waivers W-01..W-04; P0 Rust skeleton present | Updated: 2026-12-05

This is the documentation-first design set for a carrier-grade software-defined vRouter / vBNG / BRAS.
It covers architecture, interfaces, dataplane, performance, security, compliance, management, testing,
decisions, and implementation planning.

## What this is

- A reviewed architectural and interface baseline with explicit open decisions.
- Machine-readable contracts: OpenAPI 3.1 and 14 protobuf files.
- A P0 Rust workspace skeleton with 19 crates and executable unit/integration tests; no packet forwarding.
- 25 accepted Architecture Decision Records (ADR-0001..0023, ADR-0025, ADR-0026) plus proposed ADR-0024; the proposal is not approved.
- A traceability matrix from every requirement to design, API, and test.
- A classified decision register and technical recommendation set.

## What this is not

- Not a product build or tested release. Source is authorized only for P0 scope; the skeleton is
  present, but VPP, boot-to-first-packet and forwarding dataplane are not.
- Not a performance claim: all targets are unverified until benchmarked.
- Not a compliance claim: PTA retention and access rules require legal approval.
- Not multi-node HA: v1 is single-node by ADR-0021 and ADR-0026.
- Not a stateful firewall: v1 provides stateless ACLs by ADR-0023.

## Reading paths

| Reader | Start here | Then |
|---|---|---|
| Executive | [Vision](00-overview/PRODUCT_VISION.md) | [Scope](00-overview/SYSTEM_SCOPE.md), [Risks](11-implementation/RISK_REGISTER.md) |
| Architect | [System architecture](01-architecture/SYSTEM_ARCHITECTURE.md) | [Data flow](01-architecture/DATA_FLOW.md), [ADRs](10-decisions/ADR_INDEX.md) |
| Dataplane engineer | [Pipeline](04-dataplane/PACKET_PIPELINE.md) | [Memory](04-dataplane/MEMORY_OWNERSHIP.md), [Queues](04-dataplane/QUEUE_DESIGN.md) |
| Control-plane engineer | [Control plane](01-architecture/CONTROL_PLANE_ARCHITECTURE.md) | [Service contracts](03-interfaces/SERVICE_CONTRACTS.md), [Events](03-interfaces/EVENT_CATALOG.md) |
| Integrator | [API catalog](03-interfaces/API_CATALOG.md) | [OpenAPI](03-interfaces/openapi/vrouter-v1.yaml), [gRPC](03-interfaces/GRPC_SPECIFICATION.md) |
| NOC/operations | [CLI](03-interfaces/CLI_SPECIFICATION.md) | [SNMP](08-management/SNMP_ARCHITECTURE.md), [Telemetry](08-management/TELEMETRY.md) |
| Compliance | [PTA](07-compliance/PTA_REQUIREMENTS.md) | [CGNAT logging](07-compliance/CGNAT_LOGGING.md), [Retention](07-compliance/RETENTION_POLICY.md) |
| QA | [Test strategy](09-testing/SYSTEM_TEST_STRATEGY.md) | [Failure tests](09-testing/FAILURE_TEST_STRATEGY.md), [Benchmarks](05-performance/BENCHMARK_PLAN.md) |

## Document map

| Section | Contents | Count |
|---|---|---:|
| [00 Overview](00-overview/) | Vision, scope, requirements, glossary | 4 |
| [01 Architecture](01-architecture/) | System, language allocation, control plane, dataplane, HAL, process, dependencies, data flow, exact NIC qualification, hwprobe implementation | 10 |
| [02 Subsystems](02-subsystems/) | Routing, BGP, OSPF, IS-IS, VRF, PPPoE, IPoE, RADIUS, RADIUS group steering, DHCP, IPv6, NAT44, CGNAT, PBA, NET44, DET44, QoS, HQoS, ACL, ASN classification, Filter-Id policy, policy precedence, proposed stateful firewall | 23 |
| [03 Interfaces](03-interfaces/) | API catalog, service contracts, internal APIs, events, CLI, REST, gRPC, errors, OpenAPI, protobuf | 8 + contracts |
| [04 Dataplane](04-dataplane/) | Pipeline, memory, RX/TX, queues, NUMA, session lookup, FIB | 7 |
| [05 Performance](05-performance/) | Requirements, CPU, memory, benchmarks, scaling, extreme CPU optimization | 6 |
| [06 Security](06-security/) | Threat model, architecture, trust boundaries, test plan | 4 |
| [07 Compliance](07-compliance/) | PTA, CGNAT logging, audit, retention | 4 |
| [08 Management](08-management/) | CLI, web GUI, SNMP, telemetry | 4 |
| [09 Testing](09-testing/) | Unit, integration, system, performance, failure | 5 |
| [10 Decisions](10-decisions/) | 26 ADR files (ADR-0024 proposed; ADR-0025/0026 accepted) + index | 27 |
| [11 Implementation](11-implementation/) | Blueprint, modules, roadmap, risks, traceability, gates, G0 closure plan | 7 |
| [12 Validation](12-validation/) | Validation report, completeness, open questions, technical recommendations, decision closure plan | 5 |

## Language allocation

The language boundary is explicit: the complete vRouter control plane is Rust; the VPP/DPDK packet dataplane and custom dataplane plugins are C/C++. See [Language Allocation](01-architecture/LANGUAGE_ALLOCATION.md).

## Design invariants

1. The dataplane never blocks on the control plane or storage.
2. One writer per state; no shared mutable memory across processes.
3. Every packet-stage has counters; every failure has an alarm and a runbook.
4. Contracts are versioned; breaking changes require a new major.
5. Every administrative action is authorized and audited.
6. Unsupported modes fail explicitly; there is no silent fallback.
7. Performance and compliance claims require measured or legal evidence.

## Validation

- Current check (2026-12-05): 0 broken relative links, 0 duplicate document IDs.
- Contract CI (`.github/workflows/contracts.yml`) compiles all 14 protobuf files and validates the OpenAPI revision with Buf lint/breaking and oasdiff; run status is reported by CI.
- Rust P0 CI (`.github/workflows/rust.yml`) runs pinned-toolchain fmt, clippy, workspace tests, the crate-graph check and cargo-deny.
- Current check (2026-12-05): 87 error codes registered and referenced.
- Current check (2026-12-05): 85/85 requirements traced at document level; supplemental rows remain draft.
- Open questions now include Q-01..Q-40. The 2026-12-05 owner decisions record Q-05, Q-08, Q-10, Q-14, Q-22, Q-23 and Q-24; Q-30 is reclassified to G7 and remains OPEN. Q-11 and Q-12 are resolved by accepted ADRs; Q-31 core topology and Q-32 desired CPU objectives are owner-confirmed; Q-40 RADIUS group design is project-owner-approved. Q-08 is approved only as a candidate manifest; exact SKU qualification remains open.

See [DOCUMENTATION_VALIDATION.md](12-validation/DOCUMENTATION_VALIDATION.md).

## Decision closure

Start with [DECISION_CLOSURE_PLAN.md](12-validation/DECISION_CLOSURE_PLAN.md) for the proposed v1 engineering defaults and question-by-question disposition. Then review [OPEN_QUESTIONS.md](12-validation/OPEN_QUESTIONS.md) for decisions that still require Platform, Product, Legal/Compliance, SRE or Architecture owner input. The detailed technical rationale is in [TECHNICAL_RECOMMENDATIONS.md](12-validation/TECHNICAL_RECOMMENDATIONS.md). [G0_CLOSURE_PLAN.md](11-implementation/G0_CLOSURE_PLAN.md) records the 2026-12-05 owner decisions for the seven G0 questions and the waivers W-01..W-04; it does not approve Q-30 or any question outside that list.

## License

Apache-2.0. See [LICENSE](../LICENSE).

---

## 2026-12-04 architecture expansion (draft)

New documents: [Language Allocation](01-architecture/LANGUAGE_ALLOCATION.md), [Extreme CPU Optimization](05-performance/EXTREME_CPU_OPTIMIZATION.md),
[RADIUS Filter-Id Policy Model](02-subsystems/RADIUS_FILTER_ID_POLICY_MODEL.md),
[ASN-Based Traffic Classification](02-subsystems/ASN_BASED_TRAFFIC_CLASSIFICATION.md),
[Stateful Firewall Architecture](02-subsystems/STATEFUL_FIREWALL_ARCHITECTURE.md), and
[policy precedence](02-subsystems/POLICY_PRECEDENCE.md), and [proposed ADR-0024](10-decisions/ADR-0024.md).

The compact appliance study now covers 28 physical cores (2 sockets x 14 cores), 100K sessions, 40G ingress + 40G egress,
<=10% sustained CPU and <=25% peak CPU objectives. These remain unverified feasibility targets;
64-byte full-feature line rate has an explicit cycle-budget warning. Subscriber QoS now has separate
UP (subscriber ingress/upload) and DOWN (subscriber egress/download) Filter-Id policy bindings.

ADR-0023 remains authoritative: stateful firewall is only a proposal until ADR-0024 is approved.
No source code or implementation was changed.


## Compact platform clarification (2026-12-04)

Confirmed: 2 CPU sockets x 14 physical cores per socket = 28 physical cores total. This resolves
the topology portion of Q-31 only. Exact CPU SKU, RAM/DIMM population, SMT policy, BIOS NUMA mode
and NIC/PCIe-to-socket mapping remain open. See CPU_BUDGET.md, NUMA_DESIGN.md and
HARDWARE_ABSTRACTION.md. The 56-core (2 x 28) reference profile remains separate.


### RADIUS group steering (2026-12-04)

The canonical design is [RADIUS Group Steering](02-subsystems/RADIUS_GROUP_STEERING.md): named groups directly contain authentication IP/port, accounting IP/port and 802.1Q/QinQ VLAN matches. Related designs: [RADIUS](02-subsystems/RADIUS.md), [PPPoE](02-subsystems/PPPOE.md), [IPoE](02-subsystems/IPOE.md), [CLI](03-interfaces/CLI_SPECIFICATION.md), and [Control Plane](01-architecture/CONTROL_PLANE_ARCHITECTURE.md). RADIUS group resources and structured NIC capability reporting are represented in OpenAPI and protobuf contracts. Contract CI run 47243792336 passed for the previous contract revision; the expanded NIC per-port, CPU/NUMA and hardware event contracts passed CI run 47246677909. Full cross-document validation remains pending.


### RADIUS group API contract update (2026-12-04)

The named RADIUS group contract is now represented in
[OpenAPI](03-interfaces/openapi/vrouter-v1.yaml) and [protobuf](03-interfaces/protobuf/aaa.proto).
The Subscriber session contract also exposes the pinned group name, ID and configuration generation.
The group service is hosted by the Rust `vrouter-subscriber` control-plane process; it is not a
separate state owner. These are design contracts only. No generated code or source implementation
was added. OpenAPI parsing, protobuf compilation, breaking-change checks and cross-document
validation remain pending.


### NIC vendor and speed-class baseline (2026-12-04)

The selected hardware envelope is standard PCIe Intel and NVIDIA/Mellanox Ethernet adapters with
DPDK PMDs at 10G, 25G, 40G, 100G, 200G and 400G port-rate classes. Intel candidates use
`ixgbe`/`i40e`/`ice`; NVIDIA/Mellanox candidates use `mlx5`. This is a candidate support envelope,
not a blanket SKU certification. Exact model, firmware, kernel/RDMA driver, PMD, VPP, PCIe width,
NUMA locality, queues, optics and offloads require a passing qualification record. The hardware capability API exposes exact PCI/SKU identity, adapter qualification state and per-port link, speed, media/FEC, queue, RSS and offload details.


### Exact NIC qualification and hardware discovery (2026-12-04)

Added [NIC Qualification Matrix](01-architecture/NIC_QUALIFICATION_MATRIX.md) and its [machine-readable candidate inventory](01-architecture/nic-candidate-matrix.yaml) with exact Intel and NVIDIA candidate SKUs and mandatory NIC-Q-001..014 evidence, plus [Hardware Probe Implementation Specification](01-architecture/HWPROBE_IMPLEMENTATION_SPEC.md) for the Rust `vrouter-hwprobe`, read-only C VPP plugin and versioned snapshot lifecycle. The canonical [hwcaps JSON Schema](01-architecture/hwcaps-v1.schema.json) and a [synthetic fail-closed fixture](01-architecture/hwcaps-v1.example.json) define the runtime snapshot shape. OpenAPI and protobuf now include typed CPU/NUMA/memory and per-port observations and qualification provenance. All adapter rows remain candidate until physical qualification passes. P0 phase-A discovery and fail-closed admission exist; phase B and physical qualification remain pending.

## G0 decision record (2026-12-05)

G0 passed with waivers W-01..W-04. Owner decisions are recorded for Q-05, Q-08, Q-10, Q-14, Q-22,
Q-23 and Q-24; ADR-0025 covers the durable log buffer and event pipeline, and ADR-0026 covers the
state ownership, persistence and recovery matrix. Q-08 is approved only as a candidate manifest, with
reference adapters TBD by Platform. Q-22 is approved only as a no-BOM-claim. Q-30 is reclassified to
G7 and remains open. See [G0_CLOSURE_PLAN.md](11-implementation/G0_CLOSURE_PLAN.md) for the decision
record and waiver expiry.

## P0 Rust workspace and hwprobe hardening (2026-12-05)

The P0 skeleton is in `crates/` with 19 workspace members and no VPP binary linkage:

- `vrouter-common`: registered error codes, typed IDs, RFC 3339 time and tracing initialization.
- `vrouter-proto`: tonic/prost bindings generated from the 14 canonical protobuf files.
- `vrouter-dp`: `DataplaneClient` dry-run/stage/apply/abort boundary plus an in-memory fake.
- `vrouter-config`: candidate/running/startup model, commit and rollback state machine, generation
  checks and storage trait.
- `vrouter-hwprobe`: phase-A sysfs/procfs plus opt-in rtnetlink discovery, optional read-only
  ethtool/devlink identity collectors, signed support-matrix verification with expiry/replay/digest
  and duplicate-identity checks, exact PCI identity matching, schema validation, atomic snapshot
  publication, a `probe` CLI with documented exit codes, and fail-closed BDF admission. Phase-B
  VPP/DPDK joins are a trait boundary only.
- Control-plane module stubs: routing, BGP, OSPF, IS-IS, BFD, subscriber, PPPoE, IPoE, RADIUS,
  policy, telemetry, log, API and CLI.

All NIC support state comes from the signed matrix. The repository candidate YAML is not trusted
for attach decisions, and no SKU is hardcoded as supported. The workspace is not a performance
claim; P0 remaining work is tracked in `AGENTS.md` and `IMPLEMENTATION_ROADMAP.md`. Lab evidence
collection is defined in [HWPROBE_LAB_RUNBOOK.md](11-implementation/HWPROBE_LAB_RUNBOOK.md); its
output is evidence input, not a support claim.
