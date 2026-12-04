# CLI Specification

> Document ID: VROUTER-IF-005 | Version: 0.1.2-draft | Status: Draft for review
> Phase: 2 | Last updated: 2026-12-05

## 1. Invocation

```text
vrouter                         interactive shell
vrouter -c "<command>"          execute one command
vrouter --format json -c "..."  machine-readable output
vrouter --host <ip> --user <u>  remote CLI over gRPC
vrouter -f <file>               batch mode
```

Exit codes: 0 success, 1 command error, 2 usage error, 3 authorization error, 4 connection error.

## 2. Modes and prompts

| Mode | Prompt | Entry | Exit |
|---|---|---|---|
| EXEC | `vrouter>` | login | `exit` |
| Privileged | `vrouter#` | `enable` | `disable` |
| Global config | `vrouter(config)#` | `configure terminal` | `end` |
| Interface | `vrouter(config-if)#` | `interface <name>` | `exit` |
| Router | `vrouter(config-router)#` | `router bgp/ospf/isis` | `exit` |
| VRF | `vrouter(config-vrf)#` | `vrf <name>` | `exit` |
| Policy map | `vrouter(config-pmap)#` | `policy-map <name>` | `exit` |
| Class map | `vrouter(config-cmap)#` | `class-map <name>` | `exit` |

## 3. Show commands

### System

```text
show version
show system resources
show system health
show platform hardware [detail]
show hardware inventory
show hardware nic [<pci-bdf>] [detail]
show hardware qualification [<status>]
show processes
show dataplane statistics
show logging [last <n>] [level <level>]
```

### Interfaces

```text
show interfaces [<name>] [brief]
show interfaces [<name>] counters [detail]
show interfaces [<name>] transceiver
show vlan [<id>]
```

### Routing

```text
show ip route [vrf <name>] [<prefix>] [summary]
show ipv6 route [vrf <name>] [<prefix>] [summary]
show ip fib [vrf <name>]
show ipv6 fib [vrf <name>]
show bgp summary
show bgp neighbors [<peer>]
show bgp ipv4 unicast [<prefix>]
show bgp ipv6 unicast [<prefix>]
show ospf [vrf <name>] neighbors
show ospf [vrf <name>] database
show isis neighbors
show isis database
show bfd neighbors
show vrf [<name>]
```

### Subscribers

```text
show subscriber summary
show subscriber session [<id> | username <name> | ip <addr> | mac <mac>]
                      [type pppoe|ipoe] [interface <name>] [vlan <id>]
                      [qinq <outer-s-vlan> <inner-c-vlan>] [radius-group <name>]
                      [state <state>] [dual-stack]
show subscriber session detail <id>
show pppoe statistics [interface <name>]
show ipoe statistics [interface <name>]
show subscriber pools [<name>]
show subscriber leases [pool <name>]
```

`show subscriber session` maps to `api.subscriber.listSessions` (`GET /subscribers/sessions`).
`mac <mac>` maps to the `client_mac` filter; `vlan` and `qinq` map to the 802.1Q and QinQ filters;
`radius-group` matches the session's pinned RADIUS group. Output columns include session ID, access
type, subscriber/username, interface, VLAN/QinQ, IPv4/IPv6 addresses, pinned RADIUS group, state and
uptime. `dual-stack` sets `dual_stack=true`; omitting the flag returns all sessions. Only `true` is
supported as a filter; there is no single-stack-only flag. `show subscriber session <id>` uses
`api.subscriber.get` for the detailed record.

### NAT and QoS

```text
show nat translations [vrf <name>] [inside <ip>] [outside <ip>]
show nat pools
show cgnat statistics
show cgnat bindings [subscriber <id>] [outside <ip>]
show pba blocks [outside <ip>]
show det44 bindings [subscriber <id>]
show qos policy [<name>]
show qos interface [<name>]
show qos hierarchy [subscriber <id>]
show acl policy [<name>]
show acl statistics [<name>]
```

### Hardware inventory

```text
show hardware inventory
show hardware nic [<pci-bdf>] [detail]
show hardware qualification [supported | supported-with-limits | candidate | unvalidated | unsupported]
request platform hardware rescan
```

The rescan command is privileged, audited, read-only and rate-limited. It refreshes discovery; it
does not rebind devices, change link settings, load firmware/DDP or reset NICs.

### Management

```text
show configuration [candidate | running | startup] [diff]
show users
show roles
show audit [last <n>] [actor <name>]
show compliance query ...
show alarms [active | history]
```

## 4. Configuration commands

### System and interfaces

```text
configure terminal
hostname <name>
interface Ethernet1/1
  description <text>
  mtu 9000
  ip address <prefix>
  ipv6 address <prefix>
  vlan <id>
  no shutdown
vlan 100
  name <name>
```

### Routing

```text
router bgp 65000
  router-id <ip>
  neighbor <ip> remote-as <asn>
  neighbor <ip> update-source <if>
  address-family ipv4 unicast
    network <prefix>
    neighbor <ip> activate
router ospf 1 vrf <name>
  router-id <ip>
  network <prefix> area <id>
router isis <name>
  net <net>
  metric-style wide
```

### VRF

```text
vrf CUSTOMER-A
  rd 65000:100
  route-target import 65000:100
  route-target export 65000:100
```

### Subscriber

```text
subscriber-profile SP-RESIDENTIAL
  qos policy QOS-100M
  acl ingress ACL-SUB
  nat policy CGNAT-DEFAULT
  session-timeout 86400
  idle-timeout 600
pppoe service-name <name>
  interface Ethernet1/1
  vlan 100
  subscriber-profile SP-RESIDENTIAL
  authentication radius-group RG1
ipoe profile IPOE-DEFAULT
  pool POOL-V4
  pool-v6 POOL-V6
  subscriber-profile SP-RESIDENTIAL
```

### NAT/CGNAT

```text
nat pool PUBLIC-1
  range 203.0.113.0 203.0.113.255
cgnat instance CGNAT-DEFAULT
  vrf default
  pool PUBLIC-1
  mode pba
  block-size 1024
  port-range 1024 65535
  logging block
nat static NET44-WEB
  inside 10.0.0.10
  outside 203.0.113.10
```

### QoS

```text
class-map CM-VOICE
  match dscp ef
policy-map QOS-100M
  class CM-VOICE
    priority level 1
    police cir 10m
  class class-default
    shape average 100m
```

### ACL

```text
ip access-list ACL-SUB
  10 permit tcp any any eq 443
  20 deny ip any any log
interface Ethernet1/1
  ip access-group ACL-SUB in
```

## 5. Commit model

```text
configure terminal
... edits ...
validate
commit
commit confirmed 5
rollback 1
abort
show configuration diff
```

- `validate` runs schema, semantic, and dry-run checks.
- `commit` is atomic across services; failure leaves running config unchanged.
- `commit confirmed` auto-rolls back after the timer unless confirmed.
- `rollback <n>` restores generation N.
- `abort` discards the candidate.

## 6. Output and filtering

```text
show ip route | include 10.0.0.0/8
show interfaces | json
show subscribers | count
show logging | begin "BGP"
```

- Table headers are stable; JSON/YAML schemas are versioned.
- Large outputs paginate; `--no-pager` disables.
- Sensitive fields are redacted as `****`.

## 7. Authorization

| Command class | Role |
|---|---|
| show | viewer |
| session disconnect, clear counters | operator |
| config edit/commit (non-security) | engineer |
| security, users, keys, upgrade | admin |
| audit/compliance | auditor/compliance |

Denied commands return `% Error: VR-AUTH-9001: permission denied` and are audited.

## 8. Examples

```text
vrouter# show subscriber summary
Total sessions: 100000  PPPoE: 70000  IPoE: 30000  Dual-stack: 50000
Setup rate: 2100/s  Teardown rate: 4800/s  Failed auth (5m): 12

vrouter# show cgnat statistics
Pool PUBLIC-1  Outside IPs: 256  Blocks used: 98000/15872  Port util: 63%
Translations: 3,982,110  Exhausted events: 0  Log loss: 0.000%
```

## 9. Related documents

- `../08-management/CLI_ARCHITECTURE.md`
- `REST_API_SPECIFICATION.md`
- `ERROR_CODE_REGISTRY.md`


## RADIUS group configuration (v1 design grammar)

```text
aaa radius group <group-name>
  authentication-server <ip-address> port <port>
  authentication-secret-ref <secret-reference> | authentication-tls-profile <tls-profile>
  accounting-server <ip-address> port <port>
  accounting-secret-ref <secret-reference> | accounting-tls-profile <tls-profile>
  authentication timeout <milliseconds> retries <count>
  accounting timeout <milliseconds> retry-policy bounded-exponential
  vlan <vlan-id-or-range> interface <access-interface>
  qinq outer-vlan <s-vlan-or-range|any> inner-vlan <c-vlan-or-range|any> interface <access-interface>
  no aaa radius group <group-name>
!
show aaa radius groups
show aaa radius group <group-name>
show aaa radius group <group-name> vlan-matches
test aaa radius group <group-name> authentication
test aaa radius group <group-name> accounting
```

The group name is the primary object. Endpoint addresses are IPv4/IPv6 literals only; defaults are UDP/1812 for authentication and UDP/1813 for accounting. Each endpoint must have exactly one secret reference or TLS profile. VLAN matches are attachment-scoped; a QinQ selector may use an explicit wildcard. The command grammar and field semantics are the v1 CLI design baseline and must be implemented consistently with `RADIUS_GROUP_STEERING.md`, OpenAPI and `aaa.proto`. Secrets are always references and are redacted in running-config output. Candidate validation rejects overlapping/ambiguous VLAN matches; no-match has no default-group fallback. Existing sessions retain their pinned group after configuration changes. CoA/Disconnect UDP/3799 is accepted only from the pinned group's authentication endpoint IP using its authentication security reference.
