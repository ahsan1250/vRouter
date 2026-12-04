# Policy Conflict and Precedence Model

> Document ID: VROUTER-SS-POL-001 | Version: 0.1.0-draft | Status: Proposed; owner approval pending
> Phase: 4 | Last updated: 2026-12-04

## 1. Purpose and status

This document defines a candidate deterministic policy-composition model across subscriber profiles,
stateless ACL, ASN-derived classification, QoS/HQoS, NAT and the proposed stateful firewall. It is
required to prevent conflicting policies from producing accidental permits, unlimited service or
partially applied subscriber state.

This is a proposed design contract, not an accepted ADR or implementation authorization. Accepted
ADR-0023 remains authoritative: v1 firewall scope is stateless ACL. Stateful firewall behavior applies
only if ADR-0024 is approved. Product must approve the precedence choices in Q-39 before they become
canonical requirements.

## 2. Non-overridable safety invariants

1. Malformed packets, invalid protocol state and explicit platform safety drops cannot be overridden
   by subscriber QoS, ASN classification or a lower-priority permit rule.
2. Access admission, anti-spoofing/uRPF, CoPP and mandatory control-plane protection are evaluated
   before subscriber service policy.
3. An explicit security deny is never converted into a permit by QoS, NAT, Filter-Id or ASN class.
4. NAT translation state is not authorization and does not imply firewall permission.
5. Missing or invalid subscriber policy must follow an explicit configured reject/quarantine/default
   policy; it must never silently become unlimited service.
6. A policy update is atomic by generation. A failed update retains the last complete active generation.

## 3. Candidate packet decision order

| Order | Domain | Candidate behavior |
|---:|---|---|
| 1 | Physical/L2 admission | Port state, allowed VLAN/QinQ, MAC and frame validation |
| 2 | Protocol safety | Parse bounds, malformed-header and fragment safety checks |
| 3 | Source validation | Subscriber binding, anti-spoofing and configured uRPF |
| 4 | Stateless security | Interface/VRF/subscriber ACL; first-match order within each ACL |
| 5 | Subscriber identity | Resolve session and immutable subscriber policy bundle |
| 6 | Stateful security | Conntrack/new-flow decision only if ADR-0024 is approved |
| 7 | NAT | Apply translation only after security authorization; preserve original/translated tuple |
| 8 | Routing | VRF FIB lookup, route policy result and egress validation |
| 9 | QoS classification | Resolve subscriber UP/DOWN policy, configured class rules and ASN metadata |
| 10 | QoS enforcement | UP ingress policing; DOWN egress shaping/HQoS; queue/scheduler admission |
| 11 | Rewrite/TX | MTU, encapsulation, checksum/offload and transmit |

The actual ordering of ACL, NAT and FIB must be validated with packet truth tables for outbound,
inbound, hairpin, fragments, IPv4/IPv6, VRF leaking and asymmetric paths. The table is a logical
security/QoS contract, not a claim that every direction executes an identical linear graph.

## 4. QoS classification precedence (candidate)

The following candidate order applies independently in UP and DOWN direction:

1. Mandatory control/exception handling that is explicitly configured and protected from subscriber
   override.
2. Explicit subscriber-profile class rule (resolved from the active Filter-Id bundle).
3. Explicit subscriber ACL/class-map match.
4. Explicit interface/VRF policy class where the operator has configured an override.
5. ASN-origin class as a policy match input or fallback class selector.
6. DSCP/PCP classification.
7. Subscriber profile default class, then system default class.

This order is provisional. The owner must decide whether ASN class can override a subscriber class or
only act as a fallback/match condition. ASN is derived from accepted BGP RIB prefix-to-origin-AS data;
it is not application identity or a trust label. Unknown, ambiguous or stale ASN mapping must fall to
the configured unknown/default class, never to a privileged class.

UP and DOWN policies are independent. UP means subscriber-to-provider ingress and requires policing;
DOWN means provider-to-subscriber egress and requires shaping/HQoS. Do not infer direction from
physical NIC RX/TX naming. Ingress shaping/queueing is a separate optional capability.

## 5. RADIUS Filter-Id and CoA conflict behavior

RADIUS Filter-Id (Attribute 11) is a named profile selector, not a rate string. The selected profile
must resolve to one explicit UP policy and one explicit DOWN policy. Duplicate, empty, unknown or
conflicting Filter-Id values follow the configured authentication policy; no unlimited fallback.

A CoA that changes subscriber QoS and any associated security profile stages all references together
and activates one generation atomically. If any component fails validation or allocation, retain the
complete previous generation and NAK. Never install UP while leaving stale DOWN, or vice versa.

## 6. ACL and firewall interaction

Within each ACL, sequence order and first-match semantics apply. Across mandatory safety checks and
explicit security policy, deny takes precedence over QoS class selection. A stateful firewall (if later
approved) must define whether existing flows retain their creation-time decision or are re-evaluated
after policy change. It must not inherit permission from NAT state. Logs are sampled/rate-limited and
must never block forwarding.

## 7. Commit-time conflict validation

The candidate/running configuration validator should reject or warn on:
- shadowed rules, unreachable classes and contradictory default actions;
- subscriber UP/DOWN profile missing one direction;
- ASN match with no defined unknown/ambiguous fallback;
- policy references to unapproved stateful firewall capabilities;
- rate/queue allocations exceeding port, worker, memory or hardware limits;
- CoA updates that cannot be staged atomically;
- security permit rules that conflict with mandatory anti-spoof or control-plane protections.

Every warning/error should include object path, policy generation, reason and suggested remediation.

## 8. Open owner decisions

Q-39 tracks the owner decision for global/interface/VRF/subscriber/ASN QoS precedence and conflict
resolution. Until approved, this document is guidance for design review only. Do not treat its
candidate order as a committed product contract.

## 9. Related documents

- QOS.md, HQOS.md, RADIUS.md, RADIUS_FILTER_ID_POLICY_MODEL.md
- ASN_BASED_TRAFFIC_CLASSIFICATION.md, ACL_SECURITY.md, STATEFUL_FIREWALL_ARCHITECTURE.md
- ../04-dataplane/PACKET_PIPELINE.md, ../05-performance/BENCHMARK_PLAN.md
- ../10-decisions/ADR-0023.md, ../10-decisions/ADR-0024.md
