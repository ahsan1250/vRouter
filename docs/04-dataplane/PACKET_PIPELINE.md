# Packet Pipeline

> Document ID: VROUTER-DP-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Packet metadata

Each packet carries a fixed-size metadata block in the VPP buffer opaque area. It is written once and
read by later stages; no stage allocates metadata.

| Field | Width | Producer | Consumers |
|---|---|---|---|
| ingress_ifindex | 32 | RX | L2, ACL, CoPP, session |
| egress_ifindex | 32 | FIB | QoS, TX |
| vrf_id | 32 | L2/session | FIB, NAT, ACL |
| l2_offset | 16 | RX | L2, rewrite |
| l3_offset | 16 | Parse | IP, ACL, NAT |
| l4_offset | 16 | Parse | ACL, NAT |
| protocol | 8 | Parse | ACL, NAT, QoS |
| session_id | 64 | Session | QoS, NAT, counters |
| subscriber_id | 64 | Session | QoS, logging |
| nat_binding_id | 64 | NAT | NAT, logging |
| qos_handle | 32 | Session/QoS | HQoS |
| acl_handle | 32 | Session/ACL | ACL |
| flags | 32 | All | Drop reason, hairpin, fragment |
| drop_reason | 16 | Any | Counters, trace |

Metadata is cache-line aligned and per-packet; no sharing between packets.

## 2. Stage contracts

### Stage 1-3: RX, DMA, RSS

| Attribute | Value |
|---|---|
| Input | Wire frame, RX descriptor |
| Output | Packet buffer in per-worker mempool, queue index |
| Owner | NIC -> worker |
| Failure | Descriptor error: drop and count; no buffer: drop and count |
| Counters | rx_packets, rx_bytes, rx_miss, rx_errors, per-queue packets |
| Debug | `show hardware-interfaces`, per-queue stats, DPDK xstats |
| Performance | Batch up to 64 descriptors per poll; no per-packet syscall |

### Stage 4-5: Parse and L2/VLAN/QinQ

| Attribute | Value |
|---|---|
| Input | Buffer + ingress metadata |
| Output | Parsed offsets, VLAN stack, normalized L2 |
| Owner | Worker |
| Failure | Malformed header: drop; unknown VLAN: drop or punt per policy |
| Counters | parse_errors, vlan_drops, qinq_drops |
| Debug | Packet trace (sampled), error counters by interface |
| Performance | Single pass, no allocation; VLAN stack in metadata |

QinQ handling: outer S-VLAN selects the access context; inner C-VLAN selects the subscriber/service.
Both tags are preserved for rewrite. Tag stripping/insertion is per interface configuration.

### Stage 6-8: Subscriber identification and session lookup

| Attribute | Value |
|---|---|
| Input | L2 metadata, PPPoE session ID or source IP |
| Output | session_id, subscriber_id, policy handles |
| Owner | Worker (per-worker session table) |
| Failure | Miss: drop or punt per policy; malformed: drop |
| Counters | unknown_subscriber, session_miss, session_hit |
| Debug | `show subscriber session`, session trace by key |
| Performance | One hash lookup; bihash with RCU; no allocation on hit |

Upstream key: `(vrf_id, pppoe_session_id, client_mac)` or `(vrf_id, src_ip)`.
Downstream key: `(vrf_id, dst_ip)` or `(vrf_id, delegated_prefix)`.

### Stage 9: Routing and FIB lookup

| Attribute | Value |
|---|---|
| Input | Packet + VRF |
| Output | Adjacency, egress interface, next-hop |
| Owner | Worker |
| Failure | Miss: drop + ICMP unreachable per policy; TTL expired: ICMP |
| Counters | fib_hit, fib_miss, ttl_expired, icmp_generated |
| Debug | `show ip route`, `show ip fib`, packet trace |
| Performance | Mtrie for IPv4/IPv6; ECMP hash; no allocation |

### Stage 10: ACL and security

| Attribute | Value |
|---|---|
| Input | Packet + ACL handle |
| Output | Permit/deny, optional remark |
| Owner | Worker |
| Failure | Deny: drop; malformed IPv6 header chain: drop |
| Counters | acl_permit, acl_deny, acl_shadowed |
| Debug | `show acl`, per-entry counters, sampled log |
| Performance | Multi-dimensional lookup; no per-packet logging |

### Stage 11: NAT/CGNAT

| Attribute | Value |
|---|---|
| Input | Packet + NAT policy handle |
| Output | Translated packet, binding ID |
| Owner | Worker (per-worker NAT table) |
| Failure | Pool exhausted: drop + alarm; checksum error: drop |
| Counters | nat_hit, nat_miss, nat_alloc, nat_exhausted, nat_drop |
| Debug | `show nat translations`, binding lookup by tuple |
| Performance | Two hash lookups (session + binding); incremental checksum |

### Stage 12-13: QoS classification and HQoS

| Attribute | Value |
|---|---|
| Input | Packet + qos_handle |
| Output | Queue index, color, drop decision |
| Owner | Worker |
| Failure | Unknown class: default; queue full: tail drop/WRED |
| Counters | qos_classified, qos_conform, qos_exceed, qos_drop, queue_depth |
| Debug | `show qos interface`, `show qos policy`, queue stats |
| Performance | Token bucket arithmetic; DRR dequeue; no allocation |

### Stage 14: MTU and fragmentation

| Attribute | Value |
|---|---|
| Input | Packet + egress MTU |
| Output | Packet, fragments, or ICMP error |
| Owner | Worker |
| Failure | Oversize with DF: ICMP PTB; fragment queue full: drop |
| Counters | mtu_drops, fragments_created, frag_queue_drops |
| Debug | `show interface`, fragment counters |
| Performance | Fragmentation is slow-path; fast path only checks MTU |

### Stage 15-17: Rewrite, TX, completion

| Attribute | Value |
|---|---|
| Input | Packet + adjacency |
| Output | Wire frame |
| Owner | Worker -> NIC |
| Failure | TX ring full: drop and count; completion error: count |
| Counters | tx_packets, tx_bytes, tx_drops, tx_errors |
| Debug | interface counters, DPDK xstats |
| Performance | Batch up to 64; checksum/TSO offload where valid |

## 3. Flow walks

### 3.1 PPPoE subscriber to Internet

```text
frame -> dpdk-input -> ethernet-input -> l2-input (S-VLAN/C-VLAN)
      -> bng-input (access port, PPPoE session id)
      -> bng-subscriber (upstream key) -> ACL -> NAT -> ip4-lookup
      -> bng-hqos (uplink/subscriber policy) -> rewrite -> dpdk-output
```

### 3.2 Internet to PPPoE subscriber

```text
frame -> dpdk-input -> ethernet-input -> ip4-lookup (VRF)
      -> ACL -> NAT reverse -> bng-subscriber (dst IP)
      -> bng-hqos (subscriber) -> PPPoE encap -> dpdk-output
```

### 3.3 IPoE subscriber to Internet

Same as PPPoE, but session identification uses `(vrf, src_ip)` and the L2 header is Ethernet (no PPPoE
encapsulation). DHCP/ARP/ND control frames are punted before session lookup.

### 3.4 IPv4 and IPv6 routing

- IPv4: longest-prefix match in the VRF's Mtrie; ECMP hash; adjacency rewrite.
- IPv6: 128-bit trie; link-local next hop includes egress interface; /128 subscriber routes.
- Inter-VRF: lookup in the ingress VRF; if policy permits leaking, the route points to a loopback or
  adjacent VRF table; the packet is re-injected with the target VRF ID. Max one leak hop in v1.

### 3.5 NAT44 / CGNAT / PBA

```text
upstream:   classify -> lookup session -> miss: allocate binding/port
            -> rewrite src -> update checksum -> FIB
downstream: FIB -> lookup session by outside tuple -> rewrite dst
            -> subscriber lookup -> QoS -> TX
```

- NAT44 basic/NAPT: dynamic per-flow binding.
- CGNAT: policy selects PBA/DET44/NAPT; outside pool may be 100.64/10 or public.
- PBA: port from the subscriber's block; block allocation is control-plane assisted and cached in the
  dataplane.
- DET44: outside tuple computed arithmetically; session table only for connection tracking.
- Hairpin: inside-to-inside packet loops within the worker, no NIC TX.

### 3.6 QoS/HQoS

Classification uses the subscriber's `qos_handle`; the handle resolves to a hierarchy node. Egress
shaping occurs after FIB selection and before rewrite. Ingress policing occurs before NAT. HQoS is
egress-only in v1; ingress is policing only.

### 3.7 QinQ

Outer S-VLAN identifies the access node/wholesale context; inner C-VLAN identifies the subscriber
service. Both tags are matched in `bng-input`; the session key includes both. Egress rewrite restores
the original tag stack. Tag manipulation is offloaded to the NIC only when it preserves the metadata
needed for accounting.

## 4. Drop reasons

| Code | Reason | Counter |
|---|---|---|
| 1 | malformed L2 | l2_drops |
| 2 | unknown VLAN | vlan_drops |
| 3 | unknown subscriber | unknown_subscriber |
| 4 | session miss | session_miss |
| 5 | ACL deny | acl_deny |
| 6 | FIB miss | fib_miss |
| 7 | TTL expired | ttl_expired |
| 8 | MTU exceeded | mtu_drops |
| 9 | NAT exhausted | nat_exhausted |
| 10 | QoS drop | qos_drop |
| 11 | buffer exhausted | buffer_drops |
| 12 | punt queue full | punt_drops |
| 13 | policy drop | policy_drops |
| 14 | fragment queue full | frag_drops |
| 15 | checksum error | checksum_drops |

## 5. Debugging

- Sampled packet trace per interface (rate-limited, metadata only, no payload).
- Per-stage counters and drop reasons.
- `show dataplane statistics` for node-level counters.
- Session/NAT lookup tools by key.
- VPP `trace` command in lab builds only; disabled in production by default.
- No payload capture in production without explicit audit and legal approval.

## 6. Performance rules

- One pass over headers; no re-parse between stages.
- Metadata in buffer opaque; no side tables.
- Batched RX/TX; vectorized graph nodes.
- No locks; RCU for table updates.
- No allocation; per-worker pools.
- Counters per-worker; aggregated by telemetry.
- Cache-line alignment for hot structures; false-sharing audit in CI.

## 7. Related documents

- `MEMORY_OWNERSHIP.md`, `RX_TX_ARCHITECTURE.md`, `QUEUE_DESIGN.md`
- `SESSION_LOOKUP.md`, `FIB_DESIGN.md`
- `../01-architecture/DATAPLANE_ARCHITECTURE.md`
- `../05-performance/CPU_BUDGET.md`

---

## 8. Directional policy and ASN classification clarification

Both subscriber UP and DOWN policies are resolved at session installation. UP means subscriber-to-
network ingress and applies ingress policing/classification; DOWN means network-to-subscriber egress
and applies shaping/HQoS. Ingress queueing is a separate capability and is not implied by policing.
Never infer subscriber direction from physical NIC RX/TX naming.

RADIUS Filter-Id resolves to immutable UP/DOWN handles; no per-packet string, RADIUS, API or database
lookup. ASN classification is derived from a generation-tagged prefix-to-origin-AS map built from the
accepted BGP RIB. The packet path uses a compact classification result; it must not parse AS_PATH or
query the RIB per packet. Handle MOAS, anycast/CDN, unknown origins, route withdrawals and VRF scope
explicitly. ASN is not an application identity or security trust assertion.

Share parsed tuple, VRF, subscriber, ASN class, firewall decision, NAT binding and QoS class metadata
across stages; avoid repeated parsing and independent duplicate classification. See the proposed ASN
and firewall architecture documents.


## 9. Compact 2x14 physical-core execution constraints

The compact appliance has 2 sockets x 14 physical cores. Worker placement is per discovered NUMA
node and NIC locality, not a hard-coded Linux CPU range. RSS queues, RX/TX descriptors, packet
mempools, subscriber/NAT shards and hot policy/FIB structures should remain socket-local. Candidate
23 dataplane workers is an upper-bound study only; reserve housekeeping, control-plane, IRQ/RCU and
service capacity before assigning workers.

The packet path must not synchronously cross sockets for subscriber state, NAT state, QoS queues or
firewall state. If a flow requires cross-worker ownership transfer, use an explicit bounded handoff
queue with affinity and backpressure; measure handoff rate, remote cache-line traffic and queue delay.
Never silently fall back to a global lock or remote shared mutable state. Report per-socket packet rate,
worker utilization, remote NUMA accesses, queue drops and memory bandwidth in compact benchmarks.
