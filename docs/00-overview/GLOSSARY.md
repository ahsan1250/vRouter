# Glossary

> Document ID: VROUTER-OV-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

| Term | Definition |
|---|---|
| AAA | Authentication, Authorization, Accounting |
| ACL | Access Control List; stateless packet filter applied in the dataplane |
| AF_XDP | Linux socket family for zero-copy userspace packet processing |
| BNG | Broadband Network Gateway; terminates subscriber sessions and routes traffic |
| BRAS | Broadband Remote Access Server; synonymous with BNG in this product |
| BFD | Bidirectional Forwarding Detection (RFC 5880) |
| bihash | VPP bounded hash table used for FIB and session lookup |
| CGNAT | Carrier-Grade NAT; large-scale NAT44 with subscriber-aware logging |
| CoA | Change of Authorization (RFC 5176) |
| CPE | Customer Premises Equipment |
| DET44 | Deterministic NAT44 mapping per RFC 7422; outside address/port derived from inside tuple |
| DPDK | Data Plane Development Kit; poll-mode drivers and memory pools |
| DPI (internal) | Dataplane Programming Interface in this document set; context disambiguates |
| DSCP | Differentiated Services Code Point (6-bit IP QoS field) |
| ECMP | Equal-Cost Multi-Path routing |
| FIB | Forwarding Information Base; dataplane lookup table derived from the RIB |
| gRPC | Typed RPC over HTTP/2 using protobuf |
| HQoS | Hierarchical QoS; parent/child scheduling and shaping |
| IPoE | IP over Ethernet subscriber access using DHCP for address assignment |
| IS-IS | Intermediate System to Intermediate System link-state routing protocol |
| LCP | Link Control Protocol in PPP |
| MIB | Management Information Base for SNMP |
| NAPT | Network Address Port Translation; NAT44 with port translation |
| NAT44 | IPv4-to-IPv4 network address translation |
| NAT64 | IPv6-to-IPv4 translation (RFC 6146) |
| NET44 | Product term for network-specific/static NAT44 mapping; not a single IETF standard term. See NET44.md |
| NX-OS | Cisco data-center network operating system; used only as a CLI interaction style reference |
| PBA | Port Block Allocation; assigns a block of outside ports to a subscriber |
| PCP | Priority Code Point in an 802.1Q VLAN tag |
| PD | IPv6 Prefix Delegation (RFC 3633) |
| PTA | Pakistan Telecommunication Authority (assumed jurisdiction; see A-04) |
| QoS | Quality of Service |
| RIB | Routing Information Base; control-plane route table |
| RSS | Receive Side Scaling; NIC flow hashing across queues |
| SFP/QSFP | Optical transceiver form factors |
| SR-IOV | Single Root I/O Virtualization; hardware NIC partitioning |
| TOCTOU | Time-of-check to time-of-use race |
| VPP | Vector Packet Processing; the selected forwarding framework |
| VRF | Virtual Routing and Forwarding instance |
| WFQ/DRR | Weighted Fair Queuing / Deficit Round Robin scheduling |
| XDP | eXpress Data Path; kernel-side eBPF hook |

## Identifier conventions

| Prefix | Meaning | Example |
|---|---|---|
| FR- | Functional requirement | FR-101 |
| NFR- | Non-functional requirement | NFR-201 |
| A- | Scope assumption | A-01 |
| ADR- | Architecture decision record | ADR-0001 |
| VR-XXX-nnnn | Error code (domain prefix) | VR-SUB-3001 |
| api.<svc>.<method> | API operation ID | api.subscriber.disconnect |
| <domain>.<entity>.<action> | Event name | subscriber.session.activated |
| cfg.<domain>.<object> | Configuration object | cfg.qos.policy |

| RADIUS group | Named AAA steering object containing authentication endpoint, accounting endpoint and access VLAN match definitions | `group1` |
| RADIUS group resolver | Rust control-plane function selecting one group from ingress attachment and 802.1Q/QinQ tags before authentication | VLAN 100 -> group1 |
| 802.1Q match | Access VLAN selector using attachment/interface and one VLAN tag | VLAN 100-110 |
| QinQ match | Access VLAN selector using attachment/interface, outer S-VLAN and inner C-VLAN | S-VLAN 200 / C-VLAN 10-30 |
