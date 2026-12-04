# Carrier-Grade Stateful Firewall Architecture (Proposal)

> Document ID: VROUTER-SS-FW-001 | Version: 0.1.0-draft | Status: Proposed; ADR-0024 required
> Phase: 4 | Last updated: 2026-12-04

## 1. Scope boundary

Accepted ADR-0023 currently limits v1 to stateless ACL, CoPP, uRPF and access-layer guards; it excludes
stateful firewall. This document proposes an expansion only. It does not silently amend ADR-0023 or
authorize implementation.

## 2. Candidate capabilities

Stateful IPv4/IPv6 policy; zone-based rules for subscriber/access/core/internet/management/service
zones; TCP state validation; bounded UDP/ICMP pseudo-state; established/related handling; per-zone
and per-subscriber connection/new-flow limits; source/destination prefix, VRF, subscriber, protocol,
ports, TCP flags/state, DSCP/PCP, interface and ASN-class matches; explicit default action; counters,
sampled/rate-limited logs; atomic commit/rollback; anti-spoofing/uRPF integration; fragment and IPv6
extension-header bounds; SYN/UDP/ICMP flood controls.

ALG, DPI, IDS/IPS, TLS interception and URL filtering are separate scopes and are not implied.

## 3. State model

Firewall conntrack state is distinct from NAT translation state. NAT binding is not proof of permission.
Define flow key (VRF/zone, protocol, directional 5-tuple), TCP states, UDP/ICMP pseudo-state, fragment
association, timeouts, half-open limits, asymmetric routing behavior, state ownership, eviction and
exhaustion. Preserve original and translated tuples where NAT is present. Shard by worker/flow affinity;
cross-worker mutation requires an explicit safe ownership/handoff model.

## 4. Packet order

Candidate stages: parse once; resolve ingress interface/VRF/subscriber/zone; anti-spoof/uRPF and
stateless prefilter; conntrack lookup or new-flow policy; enforce firewall decision; NAT with tuple
linkage; FIB and egress validation; UP/DOWN QoS at correct direction; per-worker counters and async
sampled audit. Final ACL/conntrack/NAT/FIB ordering requires truth tables for outbound, inbound,
hairpin, fragments, asymmetric and established flows. No implicit permit from NAT state.

## 5. Policy and subscriber integration

Rules are ordered, deterministic and explicitly default permit/deny. Commit validation reports shadowed
rules, conflicts and resource overcommit. Policy generation swaps atomically. Define whether policy
changes re-evaluate existing flows or preserve them until expiry. Filter-Id may reference a named
subscriber firewall profile alongside UP/DOWN QoS; CoA must apply all three policy references as one
generation, never partially.

## 6. Failure behavior

On table full or allocation failure, do not bypass inspection; use explicit fail-closed/new-flow rejection
and alarm. Existing flows continue only under last committed policy during control-plane outage.
Dataplane restart state recovery/RPO must be specified; do not promise preservation without durable
state. Logging must not block forwarding and must expose bounded spool/loss accounting. Asymmetric
routing needs state affinity or synchronization; single-node v1 does not imply multi-node sync.

## 7. Performance and security gates

100K subscribers is not 100K firewall flows. Owner must specify concurrent conntrack capacity,
flows/subscriber and new-connections/s. Benchmark established-flow fast path, new-flow path, ACL-only,
firewall+NAT, firewall+QoS and full workload at 64/128/256/512/1024/1500B and IMIX. Measure CPU,
cycles/packet, memory/flow, expiry cost, latency, loss and flood resilience. Fuzz parsers/state machine;
test fragments, TCP anomalies, IPv6 chains, spoofing, state exhaustion, hash pressure, floods, CoA
replay and log failure. Independent security review required.

## 8. Owner decision options

A) Keep stateless ACL in v1; stateful firewall post-v1.
B) Approve scoped stateful firewall in v1, excluding ALG/IPS/DPI.
C) Offer optional module with separate hardware/performance profile.

No option is selected. ADR-0024 is Proposed until owner approval.

## 9. Related

- `ACL_SECURITY.md`, `../06-security/SECURITY_ARCHITECTURE.md`, `../06-security/THREAT_MODEL.md`
- `QOS.md`, `HQOS.md`, `RADIUS_FILTER_ID_POLICY_MODEL.md`, `ASN_BASED_TRAFFIC_CLASSIFICATION.md`, `POLICY_PRECEDENCE.md`
- `../05-performance/CPU_BUDGET.md`, `../05-performance/BENCHMARK_PLAN.md`
