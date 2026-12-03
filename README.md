# vRouter

Carrier-grade software-defined vRouter / vBNG / BRAS.

This repository currently contains the **design and interface baseline**, not an implementation.
The documentation set covers architecture, dataplane, routing, subscriber management, NAT/CGNAT,
QoS/HQoS, security, compliance, management, testing, and delivery planning.

## Status

| Item | State |
|---|---|
| Architecture and subsystem design | Baseline present; not approved (30 open questions) |
| Interface contracts (OpenAPI + protobuf) | Present; compile/parse clean |
| ADRs | 23 accepted (some revised) |
| Implementation | Not started; G0 blocked by open decisions |
| Performance claims | Unverified targets; benchmark model under audit |
| Regulatory compliance | Not claimed; legal inputs open |

## Start here

- [Documentation index](docs/README.md)
- [Product vision](docs/00-overview/PRODUCT_VISION.md)
- [System architecture](docs/01-architecture/SYSTEM_ARCHITECTURE.md)
- [API catalog](docs/03-interfaces/API_CATALOG.md)
- [ADR index](docs/10-decisions/ADR_INDEX.md)
- [Implementation roadmap](docs/11-implementation/IMPLEMENTATION_ROADMAP.md)
- [Open questions](docs/12-validation/OPEN_QUESTIONS.md)
- [Technical recommendations](docs/12-validation/TECHNICAL_RECOMMENDATIONS.md)

## Scope boundaries

- v1 is single-node; multi-node HA is deferred (ADR-0021).
- v1 provides stateless ACLs, not a stateful firewall (ADR-0023).
- Native dual-stack IPv6 is core; the transition subset is limited to 464XLAT, NAT64, and DNS64 (ADR-0022).
- No MPLS, EVPN, SRv6, or GTP in v1.
- No PTA compliance claim until retention and access rules are legally approved.

## Repository layout

```text
docs/     design documentation, contracts, ADRs, validation
```

Source code, build files, and tests will be added at milestone G0 of the implementation roadmap.

## License

Apache-2.0. See [LICENSE](LICENSE).
