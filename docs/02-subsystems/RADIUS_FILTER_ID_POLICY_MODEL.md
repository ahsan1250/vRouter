# RADIUS Filter-Id Subscriber Policy Model

> Document ID: VROUTER-SS-RADIUS-002 | Version: 0.1.0-draft | Status: Proposed / owner approval pending
> Phase: 4 | Last updated: 2026-12-04

## 1. Authority

RADIUS Filter-Id (Attribute 11) selects a named subscriber service profile. It is an identifier, not
a rate string or executable policy. A profile registry owns its version and references.

## 2. Direction convention

UP = subscriber -> BNG -> provider (subscriber-side ingress/upload): classification and ingress
policing/remarking are required. Ingress queueing/shaping is optional until supported and benchmarked.

DOWN = provider -> BNG -> subscriber (subscriber-side egress/download): egress shaping and HQoS
scheduling are required. Never equate direction with physical NIC RX/TX labels.

## 3. Mapping and naming

Example: `Filter-Id = FIBER-100M` resolves to bundle `FIBER-100M`, with
`FIBER-100M-UP` and `FIBER-100M-DOWN` policy references. Optional ACL/firewall and accounting
profiles may be attached. CIR/PIR, CBS/PBS, class weights, DSCP/PCP and queue limits are explicit
fields and may differ by direction; names do not encode hidden behavior.

Canonical names: `<SERVICE>-<RATE>`, `<SERVICE>-<RATE>-UP`,
`<SERVICE>-<RATE>-DOWN`, optional `<SERVICE>-<RATE>-<DIRECTION>-<CLASS>`.

## 4. Validation and CoA

Initial contract requires one authoritative Filter-Id per session. Missing, unknown, empty, duplicate
or conflicting values follow an explicit configured authentication policy; no silent unlimited profile.
Validate both directions, port capacity, classes, queue limits, VRF and security references before
activation. Resolve names to immutable versioned handles; no string/database/RADIUS lookup per packet.

CoA stages UP and DOWN together and publishes one generation atomically. ACK only after both are
active. On any failure retain old complete policy and NAK. Define idempotency, replay protection,
duplicate CoA and timeout semantics in the RADIUS contract.

## 5. Telemetry and scale

Expose subscriber/session, Filter-Id, profile version, UP/DOWN policy handles, generation, CoA result,
policer conform/exceed/drop and egress queue/shaper counters. At 100K sessions share immutable
profile metadata; keep mutable token buckets, queues and counters direction-local. Benchmark 100K
sessions, CoA churn and policy swaps.

## 6. Related

- `QOS.md`, `HQOS.md`, `POLICY_PRECEDENCE.md`, `../04-dataplane/PACKET_PIPELINE.md`
- `../03-interfaces/protobuf/qos.proto`, `../03-interfaces/protobuf/subscriber.proto`
