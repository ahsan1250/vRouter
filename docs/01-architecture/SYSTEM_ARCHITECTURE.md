# System Architecture

> Document ID: VROUTER-AR-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Architectural baseline

vRouter is a **hybrid userspace architecture**:

- **Dataplane:** VPP (Vector Packet Processing) on DPDK with standard PCIe Intel and NVIDIA/Mellanox Ethernet adapters. The supported port-rate envelope is 10/25/40/100/200/400GbE, subject to exact-SKU qualification and PMD support. Intel uses its applicable `ixgbe`/`i40e`/`ice` PMDs; NVIDIA/Mellanox uses `mlx5`. VPP's dataplane core is C; all custom packet-processing and BNG dataplane plugins are implemented in C/C++. VPP owns
  the forwarding NICs. The kernel does not forward subscriber traffic. NIC driver binding is PMD-specific: Intel VFIO/UIO profiles and the NVIDIA/Mellanox mlx5 bifurcated kernel/RDMA model are not interchangeable.
- **Control plane:** the entire vRouter control plane is implemented in Rust, as a set of Rust processes communicating through versioned gRPC/protobuf contracts
  over Unix domain sockets. The control plane owns all authoritative state.
- **Dataplane Programming Interface (DPI):** a narrow, transactional interface from control-plane
  managers to the dataplane agent, which translates requests into VPP binary API calls.
- **Management plane:** CLI, REST/OpenAPI, gRPC, SNMP, and streaming telemetry, all terminating at the
  API gateway or telemetry service. No management client talks to VPP directly.

The decision and rejected alternatives are recorded in `10-decisions/ADR-0001.md`.

## 2. Language boundary (normative project rule)

- **Control plane = Rust only.** All vRouter control-plane processes and services—including configuration, routing-protocol control, subscriber/session management, PPPoE/IPoE control, RADIUS/DHCP clients, policy managers, telemetry, compliance logging, API gateway, CLI, hardware-probe orchestration and dp-agent—are Rust components.
- **Dataplane = C/C++.** VPP/DPDK packet processing and every custom dataplane plugin that parses, classifies, forwards, translates, filters, polices, shapes or schedules packets are C/C++ components. Existing VPP core code is C.
- **No Rust in the packet fast path.** Rust control-plane services program and reconcile the dataplane through versioned gRPC/protobuf and the Rust dp-agent to VPP binary API boundary. They do not process subscriber packets.
- **Other languages are outside the CP/DP split:** TypeScript/React is for the management UI only; SQL is for schema/query definitions; shell/Python are limited to build, packaging, test and lab automation. None may replace Rust control-plane or C/C++ dataplane components.
- C++ is permitted for dataplane modules where its use is justified and reviewed; C remains the native VPP/plugin integration baseline. No third runtime language is introduced into packet forwarding without an explicit ADR.

See LANGUAGE_ALLOCATION.md for the component-by-component ownership matrix.

## 3. Layered view

```mermaid
flowchart TB
  subgraph MGMT["Management plane"]
    CLI[CLI client]
    WEB[Web UI]
    EXT[External OSS / gRPC clients]
    SNMP[SNMP manager]
  end

  subgraph API["API and access"]
    GW[vrouter-api: REST, gRPC, WebSocket, auth, RBAC]
  end

  subgraph CP["Control plane - Rust"]
    CFG[vrouter-config: schema, candidate, commit, audit]
    RT[vrouter-routing: RIB, FIB, BGP, OSPF, IS-IS, BFD, VRF]
    SUB[vrouter-subscriber: PPPoE, IPoE, RADIUS, DHCP, pools]
    POL[vrouter-policy: NAT, CGNAT, QoS, ACL]
    TEL[vrouter-telemetry: counters, alarms, SNMP, health]
    LOG[vrouter-log: compliance and event pipeline]
    HWPROBE[vrouter-hwprobe: host inventory, signed matrix, hwcaps]
  end

  subgraph DPI["Dataplane Programming Interface"]
    AGENT[dp-agent: transaction, idempotency, reconciliation]
  end

  subgraph DP["Dataplane - VPP / DPDK"]
    VPP[VPP graph + BNG plugins]
    HWCAP[vrouter-hwcap: read-only DPDK ethdev query API]
    NIC[NIC ports, queues, RSS]
  end

  subgraph DATA["State and storage"]
    PG[(PostgreSQL)]
    CH[(ClickHouse)]
    RP[(Broker)]
    VM[(VictoriaMetrics)]
  end

  CLI --> GW
  WEB --> GW
  EXT --> GW
  SNMP --> TEL
  GW --> CFG
  GW --> RT
  GW --> SUB
  GW --> POL
  GW --> TEL
  GW --> LOG
  CFG --> RT
  CFG --> SUB
  CFG --> POL
  RT --> AGENT
  SUB --> AGENT
  POL --> AGENT
  TEL --> AGENT
  HWPROBE -->|VPP binary API; inventory only| HWCAP
  HWCAP --> VPP
  AGENT --> VPP
  VPP --> NIC
  SUB --> PG
  CFG --> PG
  LOG --> RP
  RP --> CH
  TEL --> VM
```

## 4. Runtime process model

| Process | Language | Privilege | Responsibility | Authoritative state |
|---|---|---|---|---|
| `vrouter-dp` | C (VPP + plugins) | root, CAP_NET_ADMIN, CAP_SYS_NICE, CAP_IPC_LOCK | Packet forwarding, session/FIB/NAT/QoS datapath | Derived only |
| `vrouter-config` | Rust | unprivileged | Config schema, candidate/running/startup, commit, rollback, audit | Configuration |
| `vrouter-routing` | Rust | unprivileged | RIB, FIB computation, BGP/OSPF/IS-IS/BFD, VRF | Routing state |
| `vrouter-subscriber` | Rust | unprivileged | Session lifecycle, PPPoE/IPoE, RADIUS, DHCP, pools | Subscriber state |
| `vrouter-policy` | Rust | unprivileged | NAT/CGNAT/PBA/DET44, QoS, ACL policy objects | Policy state |
| `vrouter-telemetry` | Rust | unprivileged | Counters, events, alarms, SNMP, health | Counters and alarms |
| `vrouter-log` | Rust | unprivileged | Compliance/session/NAT logging, export, integrity | Durable log buffer |
| `vrouter-api` | Rust | unprivileged | REST/gRPC/WebSocket, authentication, RBAC, rate limits | No business state |
| `vrouter-cli` | Rust | unprivileged | Local/remote CLI client | None |
| `vrouter-hwprobe` | Rust | least privilege; read-only sysfs/netlink + VPP API socket | Host/PCI/NUMA inventory, exact signed matrix matching, per-port snapshot and readiness decision | Hardware inventory snapshot |

`vrouter-dp` is the only process with access to forwarding NICs and hugepage memory. All other
processes use Unix domain sockets and TCP loopback only.

## 5. Boot and initialization sequence

Hardware admission is a two-stage gate. The host-only preflight runs before VPP can claim NICs;
runtime DPDK capabilities are then read from the VPP-owned plugin. Forwarding stays disabled until
the final exact-SKU support decision succeeds.

```mermaid
sequenceDiagram
  participant S as systemd
  participant HP as vrouter-hwprobe
  participant L as Linux sysfs/netlink
  participant DP as vrouter-dp / VPP
  participant HC as vrouter-hwcap
  participant DB as PostgreSQL
  participant CFG as vrouter-config
  participant RT as vrouter-routing
  participant SUB as vrouter-subscriber
  participant POL as vrouter-policy
  participant TEL as vrouter-telemetry
  participant API as vrouter-api
  S->>HP: host-preflight (read-only)
  HP->>L: PCI IDs, PCIe, driver, CPU/NUMA, memory
  HP->>HP: verify signed support matrix and exact host tuple
  HP-->>S: preflight allow-list or fail closed
  S->>DP: start VPP only with preflight-approved devices
  DP->>HC: start read-only DPDK capability plugin
  HP->>HC: query device-info/link/queues/RSS/offloads
  HC-->>HP: per-port DPDK runtime inventory
  HP->>HP: exact matrix + runtime validation; atomic hwcaps snapshot
  HP-->>DP: qualified device/port admission result
  DP->>DP: enable forwarding ports only after admission
  DP-->>S: dataplane ready
  S->>DB: start and migrate schema
  S->>CFG: start
  CFG->>DB: load startup config and commit journal
  CFG-->>S: ready
  S->>RT: start
  S->>SUB: start
  S->>POL: start
  RT->>CFG: subscribe to config generation
  SUB->>CFG: subscribe to config generation
  POL->>CFG: subscribe to config generation
  RT->>DP: reconcile FIB and interfaces
  SUB->>DP: reconcile established sessions
  POL->>DP: reconcile NAT/QoS/ACL
  S->>TEL: start
  S->>API: start
  TEL->>DP: attach stats reader
  API-->>S: ready after hardware and service health gates
```

Boot invariants:

1. Host-only hardware preflight and support-matrix signature verification complete before VPP is
   allowed to claim any forwarding NIC.
2. Candidate, unvalidated or unsupported NICs are not passed to the production dataplane. A lab
   qualification workflow is separate and explicitly authorized.
3. VPP starts with forwarding admission held; the read-only `vrouter-hwcap` plugin reports DPDK
   runtime capabilities, and Rust `vrouter-hwprobe` joins them by exact PCI BDF/physical port.
4. Only `supported` devices, or `supported_with_limits` devices operating within every enforced
   limit, may be enabled for forwarding.
5. Configuration managers do not program VPP until the hardware snapshot and dataplane readiness
   generation are valid.
6. The API reports ready only when hardware admission, critical services and config reconciliation
   all pass. Time-to-first-packet remains NFR-218 and must include the hardware gates.

## 6. Configuration lifecycle

```mermaid
sequenceDiagram
  participant C as CLI/Web
  participant API as vrouter-api
  participant CFG as vrouter-config
  participant M as Managers
  participant DPI as dp-agent
  participant DP as VPP
  C->>API: PUT /config/candidate (generation N)
  API->>CFG: ApplyCandidate(diff)
  CFG->>CFG: schema + semantic validation
  CFG->>M: Validate(dry-run)
  M-->>CFG: per-service validation result
  CFG-->>API: candidate valid or errors
  C->>API: POST /config/commit
  API->>CFG: Commit(transaction id)
  CFG->>M: Prepare(transaction id)
  M->>DPI: Stage(changes)
  DPI-->>M: staged
  CFG->>M: Commit(transaction id)
  M->>DPI: Apply(transaction id)
  DPI->>DP: binary API batch
  DP-->>DPI: result
  M-->>CFG: applied
  CFG->>CFG: write running config + audit record
  CFG-->>API: committed generation N+1
  API-->>C: 200 with generation
```

Rules:

- The candidate configuration is the only writable configuration.
- A commit is all-or-nothing across services. If any manager fails to apply, the transaction is
  aborted and a compensating rollback is applied to already-committed stages.
- Running configuration is written to PostgreSQL and a local checkpoint file; startup configuration is
  the last committed generation.
- Configuration generation numbers are monotonic and included in every manager state and telemetry
  record, so drift is detectable.

## 7. State ownership summary

| State | Owner | Persistence | Rebuild source |
|---|---|---|---|
| Candidate/running/startup config | `vrouter-config` | PostgreSQL + checkpoint | Database |
| RIB, adjacencies, BFD sessions | `vrouter-routing` | Checkpoint + protocol replay | Config + peers |
| Subscriber sessions | `vrouter-subscriber` | Session checkpoint (write-behind) | Checkpoint + RADIUS accounting |
| Address pools and leases | `vrouter-subscriber` | PostgreSQL | Database |
| NAT pools, mappings, PBA blocks | `vrouter-policy` | Checkpoint + database | Config + checkpoint |
| QoS/ACL policy objects | `vrouter-policy` | PostgreSQL | Config |
| FIB, session entries, NAT entries, QoS hierarchy | `vrouter-dp` | None (derived) | Control-plane reconciliation |
| Counters and alarms | `vrouter-telemetry` | VictoriaMetrics | Dataplane and services |
| Compliance records | `vrouter-log` | Broker + ClickHouse + archive | Durable pipeline |
| Audit records | `vrouter-config` and API | PostgreSQL + hash chain | Database |

No dataplane object is authoritative. Losing all VPP state must be recoverable from control-plane
state without re-authenticating subscribers.

## 8. Interface boundaries

| Boundary | Contract | Direction | Failure behavior |
|---|---|---|---|
| Management to API | OpenAPI 3.1 over TLS 1.3 | Northbound | 4xx/5xx with error registry code |
| API to services | gRPC/protobuf over UDS | East-west | Deadline, retry only idempotent calls |
| Managers to dataplane | gRPC `DataplaneService` to `dp-agent` | Southbound | Transaction abort, reconciliation retry |
| `dp-agent` to VPP | VPP binary API over shared-memory socket | Southbound | Reconnect, full resync |
| Services to DB | SQL over TLS, bounded pools | East-west | Degrade read-only, never block forwarding |
| Dataplane to telemetry | VPP stats segment, IPFIX/CT log | Async | Drop with loss counters, never block |
| Dataplane to log | IPFIX/CT log via collector | Async | Spool to disk, then drop-oldest with counter |

## 9. Failure and supervision model

- systemd supervises all processes with `Restart=on-failure`, rate limits, and watchdog timers.
- `vrouter-dp` restart triggers full control-plane reconciliation; established sessions are restored
  from the subscriber checkpoint before the dataplane is marked ready.
- `vrouter-routing` restart does not affect forwarding; FIB remains in VPP until reconciliation.
- `vrouter-subscriber` restart preserves dataplane sessions; new authentications queue or fail with a
  defined error while the service recovers.
- `vrouter-api` restart does not affect forwarding or established sessions.
- Database unavailability puts configuration and accounting into a degraded mode with bounded local
  spool; forwarding continues.
- Every service exposes `/healthz` (liveness) and `/readyz` (reconciliation generation match).

## 10. Deployment topology

```mermaid
flowchart LR
  subgraph Server["1RU server - single node"]
    subgraph CPUC["Control cores"]
      OS[Linux + systemd]
      CPROC[Rust services]
    end
    subgraph DPUC["Isolated dataplane cores"]
      W1[worker 0]
      W2[worker 1]
      WN[worker N]
    end
    HUGE[(1G hugepages)]
    NIC1[100G port access]
    NIC2[100G port network]
  end
  NIC1 --> W1
  NIC2 --> W2
  W1 --> HUGE
  CPROC <-->|UDS| W1
```

The server is not container-dependent. Management services may run in containers, but the dataplane
and its hugepages are host-native.

## 11. Architectural constraints

| ID | Constraint | Enforcement |
|---|---|---|
| C-01 | No synchronous database or network I/O in the packet path | Code review, static analysis, pipeline tests |
| C-02 | No control-plane lock held across a VPP API call | Transaction design, timeout tests |
| C-03 | No packet buffer ownership transfer between workers | Queue design, ownership tests |
| C-04 | No cross-NUMA allocation in the fast path | NUMA tests, mempool locality checks |
| C-05 | No unversioned interface | Protobuf/OpenAPI compatibility checks in CI |
| C-06 | No management command writes VPP directly | API gateway and CLI tests |
| C-07 | No performance claim without a benchmark record | Release gate |

## 12. Related documents

- `CONTROL_PLANE_ARCHITECTURE.md`, `DATAPLANE_ARCHITECTURE.md`, `LANGUAGE_ALLOCATION.md`
- `HARDWARE_ABSTRACTION.md`, `PROCESS_ARCHITECTURE.md`
- `DEPENDENCY_MAP.md`, `DATA_FLOW.md`
- `../04-dataplane/PACKET_PIPELINE.md`
- `../10-decisions/ADR-0001.md`


## RADIUS group steering architecture (proposed)

The subscriber control-plane path includes a Rust RADIUS Group Resolver. An operator-defined named group (for example `group1`) directly contains its authentication endpoint IP/port, accounting endpoint IP/port, security references and one or more 802.1Q/QinQ access VLAN match entries. The group name is the configuration object; it is not a separate realm, tenant, VRF or QoS namespace.

At session admission, trusted access-interface plus VLAN-stack metadata selects exactly one group before RADIUS authentication. The selected group identity and configuration generation are pinned to the subscriber session. Authentication and accounting may use different server addresses/ports. All groups share the global QoS/HQoS Filter-Id profile registry. See `../02-subsystems/RADIUS_GROUP_STEERING.md` and `../02-subsystems/RADIUS.md`.
