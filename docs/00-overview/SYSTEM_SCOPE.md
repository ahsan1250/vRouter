# System Scope

> Document ID: VROUTER-OV-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope statement

vRouter is a single-node, appliance-style vBNG/BRAS and vRouter for ISP access and aggregation
edges. It terminates PPPoE and IPoE subscribers, applies RADIUS-derived policy, is designed to forward
IPv4 and IPv6 traffic at up to 100G port rates subject to benchmark validation, performs NAT44/CGNAT,
enforces hierarchical QoS, and exposes CLI, REST, gRPC, SNMP, and streaming telemetry.

## 2. In scope

| Domain | v1 scope |
|---|---|
| Platform | Linux userspace appliance; DPDK/VPP dataplane; systemd supervision; A/B upgrade |
| Interfaces | 100G/25G/10G Ethernet; VLAN, QinQ; LACP (L2 only); MTU and jumbo |
| IPv4 routing | Static, connected, BGP, OSPFv2, IS-IS, ECMP, VRF, redistribution, prefix lists, route maps |
| IPv6 routing | Static, connected, BGP, OSPFv3, IS-IS, ECMP, VRF, redistribution, prefix lists, route maps |
| Subscribers | PPPoE (PADI/PADO/PADR/PADS, LCP, PAP/CHAP, IPCP, IPv6CP), IPoE (DHCPv4, DHCPv6, PD) |
| AAA | RADIUS auth/authz/accounting, interim accounting, CoA, Disconnect-Message, duplicate detection |
| Address management | IPv4/IPv6 pools, delegation pools, reservations, conflict detection |
| NAT | NAT44 basic/NAPT, CGNAT, PBA, DET44 (RFC 7422), static mappings, port exhaustion handling |
| QoS | Ingress policing, egress shaping, per-subscriber/service hierarchy, DSCP/PCP classification |
| Security | Dataplane ACL, control-plane protection, RBAC, mTLS, audit, signed configuration |
| Management | NX-OS-inspired CLI, REST/OpenAPI, gRPC, SNMPv2c/v3, WebSocket/gRPC telemetry |
| Compliance | Session and NAT allocation logging, lookup APIs, retention controls, integrity chain |
| Reliability | Process supervision, restart, reconciliation, graceful shutdown, config rollback |

## 3. Out of scope for v1

| Item | Rationale / disposition |
|---|---|
| Stateful firewall, IPS/IDS, application inspection | Separate product scope; ACL only in v1 (A-03) |
| Multi-node HA, stateful session sync, hitless upgrade | Single-node reliability only (A-01) |
| MPLS, L3VPN, EVPN, SR-MPLS, SRv6 | Not required by the v1 directive; interface boundaries reserved |
| Segment routing, VXLAN/EVPN dataplane | Out of scope; may be added behind routing adapter |
| DOCSIS, GPON, mobile core (GTP) | Not a v1 access type |
| DS-Lite, MAP-E, MAP-T, 6rd | Native dual-stack IPv6 is core; transition subset is 464XLAT/NAT64/DNS64 only (A-02) |
| Netconf/YANG server, gNMI telemetry | gRPC streaming and SNMP in v1; YANG server later |
| ML/AI in forwarding or control loop | Out of scope for v1; no dependency in either path (A-07) |
| Kubernetes-based dataplane | Management services may be containerized; forwarding is host-native |
| Custom Linux kernel or custom OS | Standard Linux only |

## 4. Supported standards (normative where applicable)

| Area | Standards |
|---|---|
| PPPoE | RFC 2516; PPP RFC 1661; LCP RFC 1661; PAP RFC 1334; CHAP RFC 1994; IPCP RFC 1332; IPv6CP RFC 5072 |
| DHCP | RFC 2131, RFC 3315, RFC 8415, RFC 3633 (PD), RFC 6939 |
| RADIUS | RFC 2865, RFC 2866, RFC 2868, RFC 2869, RFC 3579, RFC 5176 (CoA/DM) |
| NAT | RFC 4787, RFC 5382, RFC 5508, RFC 6888, RFC 6598 (100.64/10), RFC 7422 (DET44) |
| IPv6 transition | RFC 6877 (464XLAT), RFC 6146 (NAT64), RFC 6147 (DNS64) |
| Routing | RFC 4271 (BGP-4), RFC 4760, RFC 6793, RFC 8205; RFC 2328 (OSPFv2), RFC 5340 (OSPFv3); ISO 10589 / RFC 5308 (IS-IS); RFC 5880/5881 (BFD) |
| QoS | RFC 2474/2475 (DSCP), IEEE 802.1Q (PCP), RFC 2697/2698 (srTCM/trTCM) |
| Management | SNMPv2c RFC 3416, SNMPv3 RFC 3411-3415; OpenAPI 3.1; HTTP/2; TLS 1.3 |
| Time | RFC 5905 (NTP), RFC 3339 timestamps, UTC storage |

Where a term is ambiguous in the market ("NET44"), this document set defines the product meaning
explicitly and flags the standards question; see `02-subsystems/NET44.md` and ADR-0010.

## 5. Deployment model

```mermaid
flowchart LR
  subgraph Access["Access network"]
    CPE1[PPPoE CPE] --> AGG[Access switch]
    CPE2[IPoE CPE] --> AGG
  end
  AGG -->|QinQ / VLAN| P1[vRouter port 1]
  P1 --> DP[VPP dataplane]
  DP --> P2[vRouter port 2]
  P2 --> UP[Upstream router / core]
  CP[Rust control plane] <-->|binary API| DP
  CP --> RADIUS[RADIUS / AAA]
  CP --> DB[(PostgreSQL / ClickHouse)]
  CLI[CLI / Web / gRPC] <--> CP
```

Single 1RU server, two or more 100G ports. Access-facing ports carry PPPoE/IPoE; network-facing
ports carry routed uplinks. A single vRouter may serve multiple VRFs and wholesale contexts.

## 6. Scope assumptions (owner confirmation pending)

| ID | Assumption | Impact if wrong |
|---|---|---|
| A-01 | v1 is single-node; no inter-node session or NAT state sync. Process restart and BGP GR only. | Multi-node HA adds state replication, quorum, and split-brain design |
| A-02 | Native dual-stack IPv6, IPv6CP, DHCPv6, PD, IPv6 routing, and per-family accounting are core. Transition subset = 464XLAT (stateless NAT46 + stateful NAT64/DNS64); DS-Lite/MAP/6rd excluded. | Additional translation subsystems and logging schema |
| A-03 | "Firewall" means ACL/security policy; no stateful conntrack firewall. | New subsystem, performance budget, and test scope |
| A-04 | PTA means Pakistan Telecommunication Authority; retention is a legal input, not invented here. | Log schema and retention defaults must change |
| A-05 | 200 Gbps = 100G ingress + 100G egress L3 throughput at a fixed bidirectional IMIX 1:1 profile; methodology must be recorded per benchmark. 64-byte per-port and aggregate targets are measured separately. | Acceptance matrix changes; results are not portable across profiles |
| A-06 | Supported NICs: Intel E810 and NVIDIA/Mellanox ConnectX-5/6 families; exact variants, PCIe generation, firmware, driver, and DPDK versions require a validation matrix. | Offload, queue, and sizing design changes |
| A-07 | ML/AI is out of v1; no ML/AI dependency in the forwarding path or control loop. | Resource budget and data pipeline changes |
| A-08 | PostgreSQL + ClickHouse + VictoriaMetrics are bundled. Durable log buffering uses a broker abstraction; Redpanda is a candidate, Kafka is a fallback, and a native pipeline is under evaluation. | Database ADR and deployment footprint change |

## 7. Scope boundary with the repository description

The repository description says "vRouter BNG/BRAS Firewall". This document set treats "Firewall" as
dataplane ACL plus control-plane hardening. A stateful firewall is a separate subsystem with its own
performance and compliance implications; it is not silently included.
