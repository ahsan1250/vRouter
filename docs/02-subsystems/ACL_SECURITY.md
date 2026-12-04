# ACL and Dataplane Security

> Document ID: VROUTER-SS-SEC-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Scope

Stateless dataplane ACLs, control-plane policing (CoPP), unicast reverse path forwarding (uRPF), and
access-layer security features (DHCP snooping, RA guard, ND inspection). Stateful firewall and IPS are
out of scope (A-03).

## 2. ACL model

| Object | Fields |
|---|---|
| ACL | name, type (IPv4/IPv6/MAC), default action, entries, counters |
| Entry | sequence, match fields, action, optional log/sample |
| Attachment | interface ingress/egress, VRF, subscriber profile, CoPP class |

Match fields:

- source/destination prefix, protocol, source/destination port range;
- DSCP, IP precedence, TCP flags, ICMP type/code;
- VLAN ID, PCP, MAC source/destination (L2 ACL);
- fragment flag, established/related (stateless approximation only);
- ingress interface and VRF.

Actions: permit, deny, remark DSCP/PCP, redirect to next-hop/interface, police (via QoS), log/sample.

## 3. Evaluation

- Entries are evaluated in sequence order; first match wins.
- The default action is explicit (`deny` or `permit`) and must be configured.
- IPv6 ACLs parse extension headers; a configurable limit prevents header-chain DoS.
- Fragmented packets: non-first fragments are matched on L3 fields only; L4 matches are skipped.
- ACL counters are per-entry and per-worker; no atomic increment per packet.
- Logging is sampled and rate-limited; full per-packet logging is prohibited.

## 4. Control-plane policing (CoPP)

| Class | Protocols | Rate limit | Action |
|---|---|---|---|
| Critical | BFD, LACP, BGP keepalive | High priority, low rate | Permit, strict policer |
| Routing | BGP, OSPF, IS-IS | Medium | Policer |
| Management | SSH, HTTPS, gRPC, SNMP | Medium | Policer |
| Subscriber control | PPPoE, DHCP, ARP/ND, RA | High volume | Policer per interface |
| Exception | ICMP unreachable, TTL | Low | Rate-limited |
| Default | All other punted traffic | Low | Drop |

CoPP protects the CPU and the control-plane sockets. It does not replace dataplane ACLs.

## 5. uRPF

| Mode | Behavior |
|---|---|
| Strict | Source must be reachable via the ingress interface |
| Loose | Source must be reachable via any interface |
| Disabled | No check |

uRPF is applied per interface/VRF; failures are counted and optionally logged. Asymmetric routing
requires loose mode or exclusion prefixes.

## 6. Access-layer security

- DHCP snooping: trusted uplink ports, binding table, drop server messages from access ports.
- RA guard: drop Router Advertisements from subscriber ports.
- ND inspection: validate NS/NA against the binding table.
- PPPoE PADT validation: source MAC and session ID.
- ARP inspection: optional, binding-table based.
- Port security: MAC limit per access port/VLAN.

## 7. Attachment and precedence

Order of evaluation on ingress:

1. Port/VLAN admission (allowed VLANs, MAC limit).
2. L2 ACL (if configured).
3. uRPF.
4. Subscriber ACL (from RADIUS profile).
5. Interface ACL.
6. VRF ACL.
7. NAT and forwarding.

On egress:

1. Subscriber/interface egress ACL.
2. QoS marking/shaping.
3. Rewrite and TX.

Conflicting attachments are resolved by explicit precedence; the commit validator reports shadowed
entries.

## 8. Interfaces

| Interface | Type | Notes |
|---|---|---|
| `AclService.CreateAcl` | gRPC | Config commit |
| `AclService.AttachAcl` | gRPC | Interface/VRF/subscriber |
| `AclService.GetAclStats` | gRPC | Per-entry counters |
| `acl.deny.threshold` | Event | Rate alarm |
| `DataplaneService.InstallAcl` | gRPC | DPI |

## 9. Failure handling

| Failure | Behavior |
|---|---|
| ACL table full | Commit rejected; existing ACLs remain |
| Invalid entry | Commit rejected with object path |
| Counter read failure | Last value retained; staleness alarm |
| Dataplane restart | ACLs reinstalled from config |
| CoPP policer exceeded | Drop excess, count, alarm if sustained |
| uRPF false positive | Count and log; operator can exclude prefix |

## 10. Performance

- ACL lookup must be within the packet budget; VPP's ACL plugin uses a multi-dimensional lookup.
- No per-packet logging.
- Counters are per-worker; aggregation every 100 ms.
- ACL scale target: 10,000 entries per ACL, 1,000 ACLs, 100,000 attachments.

## 11. Security acceptance tests

- Permit/deny correctness for IPv4/IPv6, fragments, and extension headers.
- CoPP under flood: routing and management remain responsive.
- uRPF strict/loose behavior with asymmetric routes.
- DHCP snooping/RA guard bypass attempts.
- ACL counter accuracy under load.
- Configuration rollback restores the previous ACL set.

## 12. Related documents

- `QOS.md`, `../06-security/SECURITY_ARCHITECTURE.md`, `../06-security/THREAT_MODEL.md`
- `../04-dataplane/PACKET_PIPELINE.md`
- `../10-decisions/ADR-0019.md`

---

## 13. Stateful firewall scope boundary

Accepted ADR-0023 remains authoritative: v1 currently provides stateless ACL, CoPP, uRPF and
access-layer guards. Stateful firewall is a proposed expansion in
`STATEFUL_FIREWALL_ARCHITECTURE.md` and proposed ADR-0024; it is not an approved v1 feature.
Do not describe NAT conntrack as a firewall or claim stateful inspection until the owner approves
ADR-0024 and its dataplane, memory, threat, recovery and performance contracts.


Cross-domain security/QoS precedence and the proposed interaction with ASN and Filter-Id are specified in `POLICY_PRECEDENCE.md`. Q-39 remains open; this proposal does not change accepted ADR-0023.
