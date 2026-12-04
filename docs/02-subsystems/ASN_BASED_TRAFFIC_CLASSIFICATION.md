# ASN-Based Traffic Classification

> Document ID: VROUTER-SS-ASN-001 | Version: 0.1.0-draft | Status: Proposed / owner approval pending
> Phase: 4 | Last updated: 2026-12-04

## 1. Principle

An IP packet does not carry an ASN. ASN classification is derived from prefix-to-origin-AS data in
the accepted BGP RIB; it is not parsed directly from the packet or inferred from an arbitrary AS_PATH
position.

## 2. Control-plane model

Build a generation-tagged prefix-to-origin-AS table from the selected VRF's accepted routes. Publish
immutable snapshots to the dataplane. Packet classification may match source/destination prefix,
origin ASN, VRF, route community/tag, protocol/ports, DSCP/PCP and subscriber identity. The packet
path uses a compact classification ID/cache; it must not parse AS_PATH, query BGP, call an API or
access a database per packet.

## 3. Ambiguity and correctness

Define explicit handling for MOAS (multi-origin prefixes), anycast/CDN prefixes, AS_SET and
confederation segments, route servers, prepending, locally originated/static/IGP routes, route leaks,
VRFs, withdrawals, RPKI invalid routes and unknown origins. Ambiguous/missing origin falls to an
explicit unknown/default class, never a privileged class. ASN is an approximation of route origin,
not application identity or security trust.

## 4. Updates and policy

Build and validate a new immutable generation off the packet path; publish atomically; reclaim old
state only after worker grace periods. Bound memory and update rate. Counters: hit, miss, ambiguous,
stale generation, update failure and fallback. QoS class selection and firewall permit/deny remain
separate decisions.

## 5. Security and performance

Treat BGP data as untrusted; apply configured route policy/RPKI validation, parser bounds and update
rate limits. Benchmark table size, lookup cost, cache misses, route churn and 100K subscriber policies
at 40G each direction, independently and with QoS/firewall enabled.

## 6. Related

- `BGP.md`, `QOS.md`, `HQOS.md`, `POLICY_PRECEDENCE.md`, `STATEFUL_FIREWALL_ARCHITECTURE.md`
- `../04-dataplane/PACKET_PIPELINE.md`
