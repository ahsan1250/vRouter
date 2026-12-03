# Risk Register

> Document ID: VROUTER-IM-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 3 | Last updated: 2026-12-03

Probability and impact are H/M/L. Every H/H risk needs an owner and a mitigation before G2.

| ID | Risk | Prob | Impact | Mitigation | Owner | Trigger |
|---|---|---|---|---|---|---|
| R-01 | VPP plugin ABI breaks on upgrade | M | H | Pin VPP; ABI tests; staged upgrade | Dataplane | New VPP release |
| R-02 | 100K HQoS hierarchies miss target | M | H | Early prototype; fallback DPDK sched | QoS | P5 benchmark |
| R-03 | PPPoE scale below target | M | H | Per-worker FSM; load test at P3 | Subscriber | P3 ramp |
| R-04 | BGP edge cases cause churn | H | M | Interop suite; fuzz attributes | Routing | P2 |
| R-05 | FRR GPL contamination | L | H | No linking; legal review; native engines | Legal | Dependency review |
| R-06 | Broker license unacceptable (Redpanda candidate) | M | M | Kafka fallback; abstraction layer | Architect | License review |
| R-07 | Log volume exceeds capacity | M | H | PBA default; sampling; capacity tests | Compliance | P4 |
| R-08 | PTA retention unspecified | H | H | Configurable; no compliance claim | Product/Legal | Before GA |
| R-09 | NIC support matrix too broad | H | M | Publish supported list; reject unknown | Platform | P0 |
| R-10 | Hugepage/NUMA misconfiguration | M | H | hwprobe validation; boot checks | Platform | Deployment |
| R-11 | Clock skew breaks log ordering | M | M | NTP check; monotonic seq; alarm | Compliance | P4 |
| R-12 | Control-plane restart loses sessions | L | H | Checkpoint; RADIUS backstop; tests | Subscriber | P3 |
| R-13 | Config commit partially applies | L | H | Two-phase commit; rollback; tests | Config | P2 |
| R-14 | Memory leak in long soak | M | H | Leak tests; pool counters; 72 h soak | QA | P7 |
| R-15 | DDoS on management plane | M | M | CoPP; rate limits; OIDC; mTLS | Security | P6 |
| R-16 | Credential leakage in logs | L | H | Redaction; secret store; tests | Security | P6 |
| R-17 | Frontend XSS/CSRF | L | H | CSP; escaping; ASVS review | Frontend | P6 |
| R-18 | Benchmark hardware unavailable | M | H | Reserve lab; cloud bare metal fallback | QA | P1 |
| R-19 | Team lacks VPP/DPDK expertise | M | H | Training; senior hire; vendor support | Eng Manager | P0 |
| R-20 | Scope creep (firewall, HA, MPLS) | H | M | ADR-0021/0023; change control | Product | Ongoing |
| R-21 | IPv6 transition scope creep | M | M | ADR-0022; defer MAP/DS-Lite | Product | P4 |
| R-22 | Audit chain performance | L | M | Batch anchors; async verify | Compliance | P6 |
| R-23 | Upgrade rollback fails | L | H | A/B slots; drill every RC | Platform | P8 |
| R-24 | Third-party CVE in VPP/DPDK | M | H | SBOM; CVE monitoring; patch SLA | Security | Ongoing |
| R-25 | Documentation drift | H | M | Docs in PR; traceability matrix | Architect | Every PR |
| R-26 | PCIe Gen3 x16 cannot carry two 100G ports at full bidirectional rate | H | H | Exact BOM; one 100G full-duplex per slot or two slots/Gen4; benchmark | Platform | G0 |
| R-27 | R640 BOM, DIMM population or NUMA map is wrong | H | H | Record exact BOM, memory population, slot/NUMA map | Platform | G0 |
| R-28 | Performance pps targets are arithmetically wrong | H | H | Correct per `TECHNICAL_RECOMMENDATIONS.md`; do not use until approved | Performance/QA | G1 |
| R-29 | Blocking open questions are treated as approved defaults | H | H | Decision register sign-off; G0 gate checks | Architect/Product | G0 |

## Review cadence

- Weekly during P1-P7: top 5 risks.
- Monthly: full register.
- Before each gate: H/H risks must have evidence of mitigation.

## Escalation

Any risk that blocks a gate is escalated to the architecture owner within 24 hours with options and a
recommendation. Waivers are time-bound and recorded.
