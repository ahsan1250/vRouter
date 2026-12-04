# vRouter Documentation

> Version: 0.2.0-audit | Status: Design baseline for review; implementation not started | Updated: 2026-12-03

This is the documentation-first design set for a carrier-grade software-defined vRouter / vBNG / BRAS.
It covers architecture, interfaces, dataplane, performance, security, compliance, management, testing,
decisions, and implementation planning.

## What this is

- A reviewed architectural and interface baseline with explicit open decisions.
- Machine-readable contracts: OpenAPI 3.1 and 13 protobuf files.
- 23 Architecture Decision Records with explicit trade-offs.
- A traceability matrix from every requirement to design, API, and test.
- A classified decision register and technical recommendation set.

## What this is not

- Not source code, not a build, not a tested product.
- Not a performance claim: all targets are unverified until benchmarked.
- Not a compliance claim: PTA retention and access rules require legal approval.
- Not multi-node HA: v1 is single-node by ADR-0021.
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
| [01 Architecture](01-architecture/) | System, control plane, dataplane, HAL, process, dependencies, data flow | 7 |
| [02 Subsystems](02-subsystems/) | Routing, BGP, OSPF, IS-IS, VRF, PPPoE, IPoE, RADIUS, DHCP, IPv6, NAT44, CGNAT, PBA, NET44, DET44, QoS, HQoS, ACL | 18 |
| [03 Interfaces](03-interfaces/) | API catalog, service contracts, internal APIs, events, CLI, REST, gRPC, errors, OpenAPI, protobuf | 8 + contracts |
| [04 Dataplane](04-dataplane/) | Pipeline, memory, RX/TX, queues, NUMA, session lookup, FIB | 7 |
| [05 Performance](05-performance/) | Requirements, CPU, memory, benchmarks, scaling | 5 |
| [06 Security](06-security/) | Threat model, architecture, trust boundaries, test plan | 4 |
| [07 Compliance](07-compliance/) | PTA, CGNAT logging, audit, retention | 4 |
| [08 Management](08-management/) | CLI, web GUI, SNMP, telemetry | 4 |
| [09 Testing](09-testing/) | Unit, integration, system, performance, failure | 5 |
| [10 Decisions](10-decisions/) | 23 ADRs + index | 24 |
| [11 Implementation](11-implementation/) | Blueprint, modules, roadmap, risks, traceability, gates | 6 |
| [12 Validation](12-validation/) | Validation report, completeness, open questions, technical recommendations | 4 |

## Design invariants

1. The dataplane never blocks on the control plane or storage.
2. One writer per state; no shared mutable memory across processes.
3. Every packet-stage has counters; every failure has an alarm and a runbook.
4. Contracts are versioned; breaking changes require a new major.
5. Every administrative action is authorized and audited.
6. Unsupported modes fail explicitly; there is no silent fallback.
7. Performance and compliance claims require measured or legal evidence.

## Validation

- 0 broken relative links, 0 duplicate document IDs.
- 13/13 protobuf files compile with zero warnings.
- OpenAPI 3.1 parses: 44 paths, 46 unique operations, 29 schemas.
- 75 error codes, all registered and referenced.
- 78/78 requirements traced at document level.
- 30 open questions classified; 0 defaults approved.

See [DOCUMENTATION_VALIDATION.md](12-validation/DOCUMENTATION_VALIDATION.md).

## Next step

Resolve the blocking questions in [OPEN_QUESTIONS.md](12-validation/OPEN_QUESTIONS.md) and obtain owner
approvals. Do not start G0 until Q-05, Q-08, Q-10, Q-14, Q-22, Q-23 and Q-24 are approved and the owner
decisions in section 6 of that document are recorded. The technical analysis is in
[TECHNICAL_RECOMMENDATIONS.md](12-validation/TECHNICAL_RECOMMENDATIONS.md).

## License

Apache-2.0. See [LICENSE](../LICENSE).

---

## 2026-12-04 architecture expansion (draft)

New documents: [Extreme CPU Optimization](05-performance/EXTREME_CPU_OPTIMIZATION.md),
[RADIUS Filter-Id Policy Model](02-subsystems/RADIUS_FILTER_ID_POLICY_MODEL.md),
[ASN-Based Traffic Classification](02-subsystems/ASN_BASED_TRAFFIC_CLASSIFICATION.md),
[Stateful Firewall Architecture](02-subsystems/STATEFUL_FIREWALL_ARCHITECTURE.md), and
[proposed ADR-0024](10-decisions/ADR-0024.md).

The compact appliance study now covers 28 physical cores, 100K sessions, 40G ingress + 40G egress,
<=10% sustained CPU and <=25% peak CPU objectives. These remain unverified feasibility targets;
64-byte full-feature line rate has an explicit cycle-budget warning. Subscriber QoS now has separate
UP (subscriber ingress/upload) and DOWN (subscriber egress/download) Filter-Id policy bindings.

ADR-0023 remains authoritative: stateful firewall is only a proposal until ADR-0024 is approved.
No source code or implementation was changed.
