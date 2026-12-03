# VPP and DPDK Capability Gap Matrix

> Document ID: VROUTER-DP-008 | Version: 0.1.0-audit | Status: Draft for owner review
> Phase: 4 | Last updated: 2026-12-03

**Purpose.** Separate what VPP/DPDK provide from what the vRouter must build. This matrix is a design
audit, not a statement that any feature has been tested on the target release. The pinned baseline is
VPP 24.10 and DPDK 24.11 from `PERFORMANCE_REQUIREMENTS.md`; exact plugin/API compatibility remains a
G0 gate.

## 1. Capability legend

| Label | Meaning |
|---|---|
| Native | VPP/DPDK provides the function in the pinned release; integration and scale still need tests |
| Native with caveat | VPP provides a base function, but the vRouter needs a plugin, a control-plane adapter, or a scale fix |
| Partial | Only part of the required behavior exists; custom work is mandatory |
| Custom | No suitable VPP/DPDK feature; vRouter must implement it |
| Not available | Not provided by VPP/DPDK in the pinned release |

## 2. Capability matrix

| Subsystem | VPP native | DPDK support | Existing plugin | Custom vRouter requirement | Control-plane integration | Required dataplane state | Performance risk | Test requirement | Upstream dependency |
|---|---|---|---|---|---|---|---|---|---|
| PPPoE discovery and encap | Partial | Frame I/O only | PPPoE support is limited; not a BRAS | `bng-input`/`bng-subscriber` PPPoE handling | Session service owns discovery, PPP FSM, auth | PPPoE session key, PPP FSM, session ID | High; per-packet parse and punt | RFC 2516 conformance, 100K sessions, PADT spoof | VPP PPPoE plugin/API pin |
| PPP LCP/auth/IPCP/IPv6CP | No | No | None | Full PPP FSM in subscriber service or plugin | Subscriber service | PPP state, auth state, address bind | High; control-plane rate and state machine | PAP/CHAP, LCP options, IPCP/IPv6CP, failover | VPP API for punt/inject |
| IPoE DHCPv4 server/relay | Partial | No | DHCP client/proxy support, not a full subscriber DHCP server | DHCP server/relay and lease logic | Subscriber service, lease DB | Lease, binding, option 82 | Medium-high; punt rate and lease DB | DHCPv4 server/relay, option 82, rogue server | VPP DHCP plugin/API |
| DHCPv6 IA_NA/IA_PD | Partial | No | DHCPv6 support is not a complete BNG PD server | DHCPv6 server/relay, PD allocator | Subscriber service, lease DB | IA_NA, IA_PD, routes | Medium-high; PD route lifecycle | DHCPv6, PD exhaustion, renumbering | VPP DHCPv6/API |
| Subscriber session lookup | No | Hash/table primitives | VPP bihash | `bng-subscriber` per-worker tables | DPI install/remove | 256 B session entry, generation | High; 148.8 Mpps lookup budget | 100K/1M lookup, collision, worker restart | VPP bihash ABI |
| RADIUS auth/policy/accounting | No | No | None | Rust RADIUS client and policy resolver | Subscriber/AAA service | Transaction state, policy handles | Medium; auth rate 5K/s, CoA | FreeRADIUS + 2 commercial, IPv6 | None in VPP |
| NAT44 basic/NAPT | Yes | No | `nat44-ed` | Policy adapter and logging hooks | Policy service | NAT session/binding | Medium; 4M sessions | RFC 4787/5382/5508, 4M scale | VPP NAT44 API |
| PBA block allocation | No | No | None suitable | `bng-pba` block allocator | Policy service | Block bitmap, port bitmap, binding | High; allocation serialization | No duplicate block/port, 100K subs, reclaim | VPP plugin ABI |
| DET44 | Yes | No | `det44` | Policy adapter and historical lookup | Policy service | Subscriber range binding | Medium; deterministic mapping | RFC 7422 reproducibility, resize | VPP DET44 API |
| IPv6 core forwarding/ND | Yes | No | `ip6`/ND | Punt/RA/ND policy integration | Subscriber/IPv6 service | Neighbor cache, routes, session | Medium-high; ND/RA punt rate | ND/RA/DAD scale, ACL, uRPF | VPP IPv6 API |
| IPv6 RA/DHCPv6/PD subscriber lifecycle | Partial | No | Base RA/ND, not BNG lifecycle | Subscriber service and PD route manager | Subscriber/IPv6 service | PD prefix, route, per-family counters | High; PD scale and renumbering | Dual-stack, PD exhaustion, partial failure | VPP IPv6/API |
| NAT64/DNS64/464XLAT | Partial | No | NAT64 plugin; DNS64 not native | NAT64 policy, DNS64 resolver, CLAT interop | IPv6/policy service | NAT64 mapping, pool | Medium-high; logging and pool exhaustion | RFC 6146/6147, 464XLAT E2E | VPP NAT64 API |
| HQoS 100K x 4 classes | Partial | `rte_sched` | VPP HQoS/rte_sched limits unproven | `bng-hqos` custom scheduler | Policy/QoS service | Per-subscriber node, 400K queues | Very high; 15% overhead target | 100K hierarchies, shaping, CoA zero loss | DPDK rte_sched, VPP plugin ABI |
| ACL/CoPP/uRPF | Yes | No | VPP ACL plugin | Policy adapter and scale validation | Policy/security service | ACL tables, counters | High at 10K entries x 1K ACLs x 100K attachments | ACL conformance, CoPP flood, uRPF | VPP ACL API |
| BGP | No | No | None | Native Rust BGP engine | Routing service | RIB, Adj-RIB, policy | High; 2M IPv4/1M IPv6, 256 peers | Interop, convergence, malformed update | Rust engine; FRR fallback only |
| OSPFv2/OSPFv3 | No | No | None | Native Rust OSPF engine | Routing service | LSDB, SPF, routes | High; 10K nodes, SPF <= 1 s | Interop, auth, SPF scale | Rust engine |
| IS-IS | No | No | None | Native Rust IS-IS engine | Routing service | LSDB, SPF, routes | High; 10K nodes, L1/L2 | Interop, auth, SPF scale | Rust engine |
| BFD/LACP | Yes | No | VPP BFD/bonding/LACP | Routing/bond adapter | Routing/platform service | BFD session, LAG member | Medium; 150 ms detection | BFD timers, LAG failover | VPP BFD/bond API |
| Logging/IPFIX | Yes | No | VPP IPFIX | `vrouter-log`, PBA block events | Log service | Per-worker ring, sequence | High; 50K events/s, no forwarding block | Pipeline outage, loss count, chain | VPP IPFIX API |
| SNMP/telemetry | No | No | None | Native SNMP agent, Prometheus/gRPC | Telemetry service | MIB, counters | Medium; PEN missing | MIB walk, 10K interfaces | IANA PEN |

## 3. Unsupported or incorrectly assumed capabilities

### 3.1 VPP is not a BRAS

VPP provides forwarding, FIB, ACL, NAT and IPFIX building blocks. It does not provide a complete
PPPoE/IPoE subscriber lifecycle, RADIUS authentication, DHCP lease ownership, per-subscriber policy
resolution, or a 100K-subscriber HQoS hierarchy. The custom `bng-*` plugins and Rust services are
mandatory, not optional optimizations.

### 3.2 PBA is not a VPP NAT44 feature

`nat44-ed` provides basic/NAPT translation. It does not provide the per-outside-IP block allocator,
per-subscriber block ownership, block hold time, or block-level logging required by `PBA.md` and
`ADR-0010`. `bng-pba` is a custom plugin.

### 3.3 HQoS scale is not proven by `rte_sched`

`HQOS.md` correctly states that the DPDK `rte_sched` hierarchy has finite subport/pipe/queue limits and
that 100K subscribers x 4 classes exceeds a simple mapping. `ADR-0011` selects a custom `bng-hqos`
plugin. The VPP HQoS plugin must not be assumed to meet the target without a scale test.

### 3.4 ACL scale needs a measured limit

The VPP ACL plugin provides multi-dimensional lookup, but the target of 10,000 entries per ACL, 1,000
ACLs and 100,000 attachments is not proven. Memory, compile time, lookup latency and counter overhead
must be measured before the ACL scale is claimed.

### 3.5 Routing protocols are not in VPP

BGP, OSPF and IS-IS are native Rust engines behind `RoutingProtocolAdapter` per `ADR-0005`. VPP only
receives the resulting FIB. FRR is an arm's-length fallback, not the default, and requires legal review
for the GPL boundary.

### 3.6 IPv6 transition is a mixed capability

VPP has IPv6 forwarding and a NAT64 plugin. It does not provide DNS64, a complete 464XLAT PLAT
integration, or the subscriber-aware PD lifecycle. CLAT is outside the vRouter per `IPV6.md`. The
transition features remain separately scoped under Q-19.

### 3.7 IPFIX is not a compliance log

VPP IPFIX provides export. It does not provide the PBA block-event schema, hash chain, loss accounting,
retention, or query layer in `CGNAT_LOGGING.md`. `vrouter-log` and the broker abstraction are custom.

### 3.8 PPPoE and IPoE are punt-heavy

PPPoE discovery, LCP/auth, DHCPv4, DHCPv6 and RA/ND are punted to the control plane. The control-plane
punt path, CoPP, and per-interface rate limits are as important as the dataplane forwarding path. A
dataplane-only benchmark will not prove subscriber setup performance.

## 4. Upstream dependency and version pinning

| Dependency | Pinned value | Risk | Required control |
|---|---|---|---|
| VPP | 24.10 | Plugin ABI, API CRC, node behavior | Pin exact build; ABI/API test per upgrade |
| DPDK | 24.11 | PMD, mempool, rte_sched behavior | Pin; NIC PMD qualification |
| Debian | 13 | Kernel, toolchain, library versions | Pin image; CVE process |
| Linux kernel | 6.x | VFIO, IOMMU, hugepages, isolcpus | Pin validated kernel; no rolling updates |
| NIC firmware | TBD per variant | Link, RSS, offload, ABI | Q-08/Q-30 support matrix |
| Rust routing engines | Repository version | Protocol correctness | Conformance and interop per release |
| PostgreSQL | 16 | Schema, WAL, replication | ADR-0015; backup/restore drill |
| ClickHouse | Not pinned | Query/ingest compatibility | ADR-0015; pin before G0 |
| Broker | Kafka-compatible interface | License, compatibility | ADR-0014/0015; Q-10/Q-23 |
| FRR fallback | Not pinned | GPL boundary, version | Legal review; arm's-length process only |

The VPP plugin ABI is the highest-risk pin. A VPP upgrade can change node APIs, counters, and plugin
entry points even when the forwarding result looks correct. Every upgrade needs an ABI/API test, a
functional regression, and a performance regression before it is supported.

## 5. What this matrix does not prove

- It does not prove any feature works on VPP 24.10 or DPDK 24.11.
- It does not prove 100K subscribers, 4M NAT sessions, 400K QoS queues, or 148.8 Mpps.
- It does not approve a NIC, firmware, or DPDK PMD.
- It does not resolve Q-08, Q-10, Q-11, Q-14, Q-19, Q-21, Q-22, Q-23, Q-29 or Q-30.

## 6. Related documents

- `../10-decisions/ADR-0001.md`, `ADR-0003.md`, `ADR-0005.md`, `ADR-0009.md`, `ADR-0010.md`, `ADR-0011.md`, `ADR-0014.md`, `ADR-0015.md`, `ADR-0020.md`
- `../02-subsystems/PPPOE.md`, `IPOE.md`, `NAT44.md`, `PBA.md`, `DET44.md`, `IPV6.md`, `HQOS.md`, `ACL_SECURITY.md`, `RADIUS.md`, `CGNAT.md`
- `../07-compliance/CGNAT_LOGGING.md`
- `PACKET_PIPELINE.md`, `SESSION_LOOKUP.md`, `MEMORY_OWNERSHIP.md`
- `CROSS_DOCUMENT_FEASIBILITY_AUDIT.md`, `RESOURCE_RECONCILIATION.md`
