# CLI Architecture

> Document ID: VROUTER-MG-001 | Version: 0.1.1-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-05

## 1. Goals

An NX-OS-inspired hierarchical CLI with predictable grammar, context help, completion, validation,
candidate configuration, commit/rollback, RBAC, and audit. The CLI is a client of `vrouter-api`; it never
talks to VPP or a service directly.

## 2. Modes

| Mode | Prompt | Purpose |
|---|---|---|
| EXEC | `vrouter>` | Read-only show commands |
| Privileged EXEC | `vrouter#` | All show, debug, clear, session actions |
| Global config | `vrouter(config)#` | System-wide configuration |
| Interface config | `vrouter(config-if)#` | Interface/VLAN |
| Router config | `vrouter(config-router)#` | BGP/OSPF/IS-IS |
| VRF config | `vrouter(config-vrf)#` | VRF and route targets |
| Policy config | `vrouter(config-pmap)#` | QoS/ACL policy objects |
| Subscriber profile | `vrouter(config-subprof)#` | Subscriber policy bundle |

Mode transitions are explicit (`configure terminal`, `interface ...`, `exit`, `end`). `end` returns to
privileged EXEC.

## 3. Grammar

```text
command      := verb [object] [modifiers] [filters]
verb         := show | configure | no | clear | debug | commit | rollback | copy | ping | traceroute
object       := interface | ip | ipv6 | bgp | ospf | isis | vrf | subscriber | nat | cgnat |
                qos | acl | policy-map | class-map | logging | system | platform
modifier     := <name> | <value> | detail | summary | brief | all | json | yaml
filter       := "|" (include | exclude | begin | count) <string>
```

Rules:

- Keywords are case-insensitive; object names are case-sensitive unless declared otherwise.
- Values are typed (integer, rate, prefix, MAC, enum) and validated before execution.
- `?` shows context help; `TAB` completes keywords and object names.
- `no` negates or removes the following object.
- `|` filters operate on rendered output, not on data.
- Ambiguous abbreviations are rejected; unique prefixes are accepted.

## 4. Parser and registry

```mermaid
flowchart LR
  IN[Input line] --> LEX[Lexer]
  LEX --> PARSE[Parser]
  PARSE --> AST[AST]
  AST --> REG[Command registry lookup]
  REG --> VAL[Argument validation]
  VAL --> EXEC[Executor]
  EXEC --> API[vrouter-api gRPC]
  API --> OUT[Renderer]
```

Command registry entry:

| Field | Description |
|---|---|
| command_id | Stable ID, e.g. `show.ip.route` |
| path | Token path (`show`, `ip`, `route`) |
| modes | Allowed CLI modes |
| args | Typed arguments, ranges, defaults |
| handler | API operation ID |
| rbac | Required role/permission |
| help | Short and long help |
| examples | Usage examples |
| audit | Whether execution is audited |

The registry is the single source of truth for parsing, help, completion, and authorization. Adding a
command requires a registry entry and an API operation; no ad-hoc parsing.

## 5. Configuration lifecycle

| Command | Action |
|---|---|
| `configure terminal` | Enter global config; create candidate from running |
| edit commands | Modify candidate only |
| `validate` | Run schema, semantic, and dry-run validation |
| `commit` | Commit candidate atomically |
| `commit confirmed <min>` | Commit with automatic rollback unless confirmed |
| `rollback <n>` | Replace candidate/running with a previous generation |
| `abort` | Discard candidate |
| `show configuration candidate` | Display candidate diff |
| `show configuration running` | Display running config |
| `copy running-config startup-config` | Persist startup config |

Commit output includes generation, per-service result, and duration. Failures return the object path and
error code.

## 6. Command to API mapping (excerpt)

| CLI command | API operation | Service |
|---|---|---|
| `show version` | `api.system.getVersion` | System |
| `show system resources` | `api.system.getResources` | System |
| `show interfaces` | `api.interface.list` | Interface |
| `show interfaces counters` | `api.interface.getCounters` | Interface |
| `show ip route` | `api.routing.getIpv4Routes` | Routing |
| `show ipv6 route` | `api.routing.getIpv6Routes` | Routing |
| `show bgp summary` | `api.routing.getBgpPeers` | Routing |
| `show subscriber summary` | `api.subscriber.getSummary` | Subscriber |
| `show subscriber session` | `api.subscriber.listSessions` (`GET /subscribers/sessions`) | Subscriber |
| `show pppoe statistics` | `api.subscriber.getPppoeStats` | Subscriber |
| `show ipoe statistics` | `api.subscriber.getIpoeStats` | Subscriber |
| `show nat translations` | `api.nat.listTranslations` | NAT |
| `show cgnat statistics` | `api.nat.getCgnatStats` | NAT |
| `show qos policy` | `api.qos.listPolicies` | QoS |
| `show qos interface` | `api.qos.getInterfaceStats` | QoS |
| `show platform hardware` | `api.system.getHardware` | System |
| `show dataplane statistics` | `api.system.getDataplaneStats` | System |
| `show processes` | `api.system.listProcesses` | System |
| `show logging` | `api.system.getLogs` | System |
| `show system health` | `api.system.getHealth` | System |
| `configure terminal` | `api.config.beginCandidate` | Config |
| `interface Ethernet1/1` | `api.config.editInterface` | Config |
| `vlan 100` | `api.config.editVlan` | Config |
| `router bgp 65000` | `api.config.editBgp` | Config |
| `vrf CUSTOMER-A` | `api.config.editVrf` | Config |
| `policy-map QOS-100M` | `api.config.editPolicyMap` | Config |
| `commit` | `api.config.commit` | Config |

## 7. Output and rendering

- Default: human-readable table with headers.
- `| json` and `| yaml`: machine-readable, schema-versioned.
- Pagination for large outputs; `--no-pager` for scripts.
- Truncation is explicit (`... 1,234 more`), never silent.
- Errors: `% Error: <code>: <message>` with object path.
- Sensitive values are redacted.

## 8. Completion and help

- Context help from the registry, not hardcoded strings.
- Completion for keywords, interface names, VRF names, policy names, prefix lists.
- Dynamic completion queries the API with a short timeout and caches results.
- Help includes syntax, argument types, defaults, and examples.

## 9. Authorization and audit

- Each command declares a permission; RBAC is enforced by the API, not only the CLI.
- Denied commands return `VR-AUTH-9001` and are audited.
- Config changes are audited with actor, mode, before/after hash.
- `debug` commands require `admin` and are time-limited.

## 10. Non-interactive use

- `vrouter -c "show ip route"` executes one command and exits.
- `vrouter --format json` for scripts.
- Batch mode reads commands from a file; stops on error unless `--continue`.
- Exit codes: 0 success, 1 command error, 2 usage error, 3 authorization error.

## 11. Failure handling

| Failure | Behavior |
|---|---|
| API unreachable | Clear error, no partial config |
| Commit timeout | Report unknown state; `show configuration` to reconcile |
| Candidate conflict | Reject commit with generation mismatch |
| Invalid command | No side effects; help hint |
| Output too large | Paginate or truncate explicitly |
| Auth token expired | Re-authenticate; no command executes |

## 12. Related documents

- `../03-interfaces/CLI_SPECIFICATION.md`
- `../03-interfaces/REST_API_SPECIFICATION.md`
- `WEB_GUI_ARCHITECTURE.md`
- `../10-decisions/ADR-0016.md`
