# Dataplane Architecture

> Document ID: VROUTER-AR-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Selection

The dataplane is **VPP on DPDK with BNG-specific plugins implemented in C/C++**, not a from-scratch DPDK application. VPP core and its native graph/plugin interfaces are C; custom dataplane code may be C or C++ under the ABI and performance constraints below.
VPP provides mature graph scheduling, DPDK integration, IPv4/IPv6 FIB, ACL, NAT44 endpoint-dependent,
deterministic NAT, IPFIX export, and a stable binary API. The product adds only the stages VPP does not
provide at carrier scale: PPPoE/IPoE subscriber classification, subscriber session binding, PBA,
per-subscriber HQoS, and BNG counters.

Rejected alternatives and the escape hatch to a custom DPDK node are documented in ADR-0001.

## 2. Graph and plugin map

```mermaid
flowchart LR
  RX[dpdk-input] --> ETHER[ethernet-input]
  ETHER --> VLAN[L2 input: VLAN/QinQ]
  VLAN --> BNGIN[bng-input: access classification]
  BNGIN --> PPPSESS[pppoe-session / ipoe-session]
  PPPSESS --> BNGSUB[bng-subscriber: session lookup + policy]
  BNGSUB --> IPIN[ip4-input / ip6-input]
  IPIN --> ACL[acl-plugin]
  ACL --> NAT[nat44-ed / det44 / bng-pba]
  NAT --> FIB[ip4-lookup / ip6-lookup]
  FIB --> QOS[bng-hqos: egress classification and shaping]
  QOS --> REWRITE[bng-output: rewrite and counters]
  REWRITE --> TX[interface-output / dpdk-output]
```

### 2.1 VPP-native components used

| Component | Use |
|---|---|
| `dpdk-input` / `dpdk-output` | Poll-mode NIC access, RSS, descriptor rings |
| `ethernet-input` | L2 header validation, MAC handling |
| `l2input` | VLAN and QinQ tag handling, bridge domains for L2 wholesale |
| `ip4-input`, `ip6-input` | Header validation, checksum, protocol dispatch |
| `ip4-lookup`, `ip6-lookup` | FIB lookup with Mtrie and bihash |
| `acl-plugin` | Stateless permit/deny with counters |
| `nat44-ed` | Endpoint-dependent NAT44/NAPT |
| `det44` | Deterministic NAT44 (RFC 7422) |
| `ipfix-export` | Flow and NAT event export |
| `ip4-rewrite`, `ip6-rewrite` | Header rewrite and adjacency |
| `interface-output` | TX queue selection |
| `stats` segment | Per-interface and per-node counters |

### 2.2 vRouter plugins

| Plugin | Responsibility | Node(s) | Owner |
|---|---|---|---|
| `bng-input` | Identify access port, VLAN/QinQ, PPPoE vs IPoE, subscriber context | `bng-input` | Dataplane |
| `bng-subscriber` | Session lookup (upstream/downstream), policy binding, counters | `bng-subscriber` | Dataplane |
| `bng-pba` | Port block allocation and translation for PBA mode | `bng-pba` | Dataplane |
| `bng-hqos` | Per-subscriber/service hierarchy, shaping, policing, scheduling | `bng-hqos` | Dataplane |
| `bng-output` | Egress rewrite, encapsulation, final counters | `bng-output` | Dataplane |
| `bng-counters` | Per-stage, per-subscriber, per-policy counters | inline | Dataplane |

All custom dataplane plugins are written in C/C++ against the VPP plugin ABI pinned per release. C is the default for direct VPP integration; C++ is allowed for isolated modules where justified, with explicit ABI-safe C boundaries and no exceptions/RTTI crossing the VPP C ABI. Plugins do not call Rust code and must not embed a Rust runtime. They exchange data with the control plane only through the VPP binary API and the stats segment.
They exchange data with the control plane only through the VPP binary API and the stats segment.

## 3. C/C++ implementation constraints

- Packet parsing, classification, session lookup, FIB interaction, NAT/CGNAT, ACL, QoS/HQoS, policing, shaping, encapsulation and packet rewrite execute in C/C++ dataplane code (including VPP-native nodes).
- No Rust function, FFI callback into the control plane, database client, RADIUS client or management API is called from the packet fast path.
- C++ modules must expose a stable C-compatible plugin boundary; exceptions, STL ownership and C++ object lifetimes must not cross that boundary.
- C/C++ dataplane code follows the same no-allocation/no-blocking, per-worker ownership, NUMA-locality and bounded-queue rules as the VPP graph.
- The control plane remains Rust and programs dataplane objects through dp-agent and the VPP binary API.

## 4. Worker and queue model

- One VPP worker per physical dataplane core. SMT is disabled for workers.
- Each worker owns a set of RX queues and the corresponding TX queues.
- RSS distributes flows; queue-to-worker mapping is fixed at startup.
- No worker touches another worker's session table, mempool, or counters.
- Control-plane cores are excluded from the VPP `cpu` configuration.
- The main thread handles API and CLI; it does not process packets.

```mermaid
flowchart TB
  subgraph NUMA0["NUMA node 0"]
    NIC0[100G port 0] --> Q00[queue 0]
    NIC0 --> Q01[queue 1]
    NIC1[100G port 1] --> Q10[queue 2]
    NIC1 --> Q11[queue 3]
    Q00 --> W0[worker 0]
    Q01 --> W1[worker 1]
    Q10 --> W2[worker 2]
    Q11 --> W3[worker 3]
    W0 --> P0[(mempool 0)]
    W1 --> P0
    W2 --> P1[(mempool 1)]
    W3 --> P1
  end
```

## 5. Packet ownership and buffer lifecycle

| Stage | Buffer owner | Mutation allowed | Next owner |
|---|---|---|---|
| RX | NIC DMA into mempool buffer | No | Worker |
| Parse/classify | Worker | Metadata only | Worker |
| Session/NAT/QoS | Worker | Header rewrite only at defined points | Worker |
| TX | Worker | Yes | NIC |
| TX completion | NIC/driver | No | Mempool |

Rules:

- A buffer is owned by exactly one worker at any time.
- Buffers are never enqueued to another worker in the fast path.
- No `malloc`, `free`, or blocking call is permitted between RX and TX.
- Cloning is limited to multicast/replication cases and counted.
- Buffer leaks are detected by mempool in-use counters and a periodic audit.

## 6. Pipeline stages and failure policy

| # | Stage | Input | Output | Failure policy | Counters |
|---|---|---|---|---|---|
| 1 | NIC RX | Wire frame | Buffer + RX descriptor | Drop, increment rx_miss | `rx_packets`, `rx_miss`, `rx_errors` |
| 2 | DMA/descriptor | Descriptor ring | Packet buffer | Drop | `rx_descriptor_errors` |
| 3 | RSS/queue select | Frame hash | Worker queue | Hardware-defined | per-queue packets |
| 4 | Parse | Buffer | Parsed headers | Malformed: drop | `parse_errors` |
| 5 | L2/VLAN/QinQ | Parsed L2 | Normalized L2 metadata | Unknown VLAN: drop or punt per policy | `vlan_drops` |
| 6 | Subscriber identification | L2 metadata + port | Subscriber context | Unknown: drop/punt | `unknown_subscriber` |
| 7 | PPPoE/IPoE classification | Session context | Session key | Malformed: drop | `pppoe_*`, `ipoe_*` |
| 8 | Session lookup | Session key | Session entry | Miss: drop or slow-path punt | `session_miss` |
| 9 | Routing/FIB lookup | Packet + VRF | Adjacency | Miss: drop + ICMP per policy | `fib_miss` |
| 10 | ACL/security | Packet + policy | Permit/deny | Deny: drop | `acl_deny` |
| 11 | NAT/CGNAT | Packet + mapping | Translated packet | Exhaustion: drop + alarm | `nat_*` |
| 12 | QoS classification | Packet + policy | Queue/class | Unknown: default class | `qos_classified` |
| 13 | HQoS scheduling | Queue | Scheduled packet | Tail drop / WRED | `qos_drops` |
| 14 | MTU/fragmentation | Packet | Fragments or ICMP | Oversize: drop + ICMP | `mtu_drops` |
| 15 | Forwarding/rewrite | Packet + adjacency | Rewritten frame | Drop | `tx_errors` |
| 16 | NIC TX | Frame | Wire | Drop | `tx_packets`, `tx_drops` |
| 17 | TX completion | Descriptor | Free buffer | Leak detection | `tx_completed` |

Detailed input/output structures and per-stage contracts are in `../04-dataplane/PACKET_PIPELINE.md`.

## 7. Slow path and exception handling

The fast path punts to the control plane only for:

- PPPoE discovery frames (PADI/PADR) and LCP/auth packets;
- DHCPv4/DHCPv6/RS/RA control packets for IPoE;
- ARP/ND;
- IP fragments that require reassembly (bounded queue);
- packets destined to the router's own control-plane IP;
- TTL expiry, ICMP generation, and unreachable conditions;
- unknown sessions when policy is `punt` rather than `drop`.

Punt uses a dedicated, bounded queue with rate limiting. Punt queue exhaustion increments a counter and
drops; it never blocks a worker.

## 8. Dataplane programming interface

All control-plane changes reach VPP through `dp-agent`:

```mermaid
sequenceDiagram
  participant M as Manager
  participant A as dp-agent
  participant V as VPP
  M->>A: Stage(txn, objects)
  A->>A: validate, build binary API batch
  A-->>M: staged + rollback token
  M->>A: Apply(txn)
  A->>V: batch begin
  A->>V: add/del messages
  A->>V: batch end
  V-->>A: per-message results
  A-->>M: applied or failed
  Note over A,V: On failure, compensating batch removes partial objects
```

Properties:

- **Idempotent:** re-applying the same object version is a no-op.
- **Generation-tagged:** each object carries `generation`; stale writes are rejected.
- **Batched:** route/session updates are grouped to bound API overhead.
- **Reconcilable:** `dp-agent` can dump VPP state and diff it against the control plane.
- **Isolated:** no manager has a VPP socket; only `dp-agent` does.

## 9. Performance controls

| Control | Implementation |
|---|---|
| Vectorization | VPP graph node batching; no per-packet function pointer chains outside graph |
| Cache locality | Per-worker session tables, per-NUMA mempools, cache-line-aligned counters |
| Lock-free reads | RCU/bihash for FIB and session lookup; control-plane writes are quiesced |
| Bounded queues | All rings and punt queues have fixed depth and drop counters |
| No allocation | Preallocated session/NAT/QoS objects from per-worker pools |
| Batch counters | Per-worker counters flushed to stats segment every 100 ms |
| Offloads | RSS, checksum, TSO/GSO, VLAN strip/insert where semantics permit |
| Poll mode | No interrupts on dataplane cores; MSI-X only for link/error events |

## 10. Dataplane failure behavior

| Failure | Detection | Action | Subscriber impact |
|---|---|---|---|
| Worker crash | VPP watchdog / systemd | Restart worker, reassign queues, flush its sessions for reconciliation | Flows on that worker drop; sessions recover |
| NIC link down | DPDK link event | Mark interface down, withdraw routes, alarm | Traffic reroutes if alternate path |
| Queue exhaustion | Ring depth counter | Drop new packets, increment counter, alarm | Localized drop |
| Mempool exhaustion | In-use counter | Drop, alarm, rate-limited log | Localized drop |
| Plugin assertion | VPP process exit | systemd restarts `vrouter-dp`, full reconciliation | Outage until ready |
| VPP API disconnect | `dp-agent` heartbeat | Reconnect, full resync | None if dataplane continues |

## 11. Related documents

- `LANGUAGE_ALLOCATION.md`
- `../04-dataplane/PACKET_PIPELINE.md`
- `../04-dataplane/RX_TX_ARCHITECTURE.md`
- `../04-dataplane/QUEUE_DESIGN.md`
- `../04-dataplane/NUMA_DESIGN.md`
- `../04-dataplane/MEMORY_OWNERSHIP.md`
- `../10-decisions/ADR-0001.md`, `ADR-0003.md`, `ADR-0012.md`
