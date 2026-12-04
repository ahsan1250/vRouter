# Implementation Blueprint

> Document ID: VROUTER-IM-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 3 | Last updated: 2026-12-03

This document describes how the design is turned into software. It contains no implementation code.

## 1. Principles

1. Contract-first: protobuf and OpenAPI are written before implementation.
2. Vertical slices: each milestone delivers a working path through config, dataplane, API, and test.
3. One writer per state: no shared mutable state across processes.
4. Dataplane never blocks on control plane or storage.
5. Every feature has an acceptance test and an operational runbook.
6. No hidden fallback: unsupported modes fail explicitly.

## 2. Proposed repository layout

```text
Cargo.toml                 workspace
crates/
  vrouter-common/          IDs, errors, config types, telemetry helpers
  vrouter-config/          candidate/running/startup, commit engine
  vrouter-routing/         RIB, FIB shadow, VRF, policy
  vrouter-bgp/             BGP engine
  vrouter-ospf/            OSPFv2/v3
  vrouter-isis/            IS-IS
  vrouter-bfd/             BFD
  vrouter-subscriber/      session manager, pools, timers
  vrouter-pppoe/           PPPoE/PPP FSM
  vrouter-ipoe/            IPoE/DHCP integration
  vrouter-radius/          RADIUS client, CoA, accounting
  vrouter-policy/          NAT/QoS/ACL policy model
  vrouter-dp/              dp-agent, VPP binary API client
  vrouter-telemetry/       counters, SNMP, health
  vrouter-log/             compliance pipeline, audit chain
  vrouter-api/             REST/gRPC gateway
  vrouter-cli/             CLI binary
  vrouter-hwprobe/         hardware discovery and capabilities
plugins/
  vrouter-hwcap/           read-only DPDK ethdev capability API; no packet graph node
  bng-input/               access decap, session classify
  bng-subscriber/          session tables, feature bitmaps
  bng-pba/                 port-block allocation
  bng-hqos/                hierarchical scheduler
  bng-output/              rewrite, counters
proto/                     protobuf sources (mirrors docs/03-interfaces/protobuf)
api/                       OpenAPI source (mirrors docs/03-interfaces/openapi)
web/                       React/TypeScript UI
deploy/                    systemd units, packaging, A/B upgrade
tests/                     integration, system, performance harness
tools/                     codegen, lab automation, benchmark records
docs/                      this documentation set
```

## 3. Language ownership

- Every vRouter control-plane crate/process is Rust. This includes dp-agent, protocol control, subscriber/session managers, RADIUS/DHCP, policy managers, telemetry, logging, API gateway, CLI and hardware orchestration.
- vrouter-dp, VPP graph nodes and custom packet-processing plugins are C/C++. C is the native VPP integration language; C++ is allowed for selected dataplane modules behind a C-compatible ABI.
- The `vrouter-hwcap` VPP plugin is a read-only management/diagnostic API component; it is not a packet graph node and does not configure NICs. Rust `vrouter-hwprobe` owns discovery normalization and support decisions. The packet fast path must never call into Rust control-plane code. All CP-to-DP programming crosses the versioned VPP binary API boundary.
- TypeScript/React is management UI only; shell/Python are build/test/lab automation only. They are not alternative CP or DP implementation languages.

See ../01-architecture/LANGUAGE_ALLOCATION.md for the authoritative allocation matrix.

## 4. Build and toolchain

| Area | Tool |
|---|---|
| Rust | stable toolchain pinned in `rust-toolchain.toml`; workspace |
| C plugins | VPP build system + CMake; pinned VPP source |
| Protobuf | `buf` lint/breaking; `tonic`/`prost` codegen |
| OpenAPI | `spectral` lint; TypeScript client generation |
| Frontend | Node LTS, Vite, pnpm lockfile |
| Packaging | Debian packages + A/B image |
| SBOM | `cargo cyclonedx`, `syft` |

## 5. CI pipeline

| Stage | Checks | Blocking |
|---|---|---|
| Lint | fmt, clippy, eslint, buf lint, spectral | Yes |
| Unit | cargo test, vitest, CTest | Yes |
| Contract | buf breaking, OpenAPI diff, client codegen | Yes |
| Integration | lab-vm protocol suite | Yes |
| Security | cargo audit/deny, secret scan, SAST | Yes |
| Performance smoke | 64 B/IMIX 10% | Yes |
| System | lab-hw nightly | Release gate |
| Soak | 72 h | Release gate |

## 6. Milestones

| ID | Milestone | Exit criteria |
|---|---|---|
| M0 | Contracts and skeleton | Protos/OpenAPI compile; services start; CI green |
| M1 | Boot and interfaces | First packet; interface config; counters |
| M2 | Routing core | Static/connected, VRF, FIB, CLI/REST |
| M3 | BGP | eBGP/iBGP, policy, convergence |
| M4 | PPPoE + RADIUS | Session lifecycle, accounting, CoA |
| M5 | IPoE + DHCP | v4/v6/PD, leases, pools |
| M6 | NAT/CGNAT | NAT44, PBA, DET44, logging |
| M7 | QoS/HQoS | Policing, shaping, hierarchy, CoA |
| M8 | OSPF/IS-IS/BFD | Adjacency, SPF, fast failure |
| M9 | Management and compliance | GUI, SNMP, audit, retention, export |
| M10 | Hardening | Soak, chaos, security, performance |
| M11 | Release candidate | All gates pass; docs current |

## 7. Definition of done

A feature is done only when:

- contract and design docs are updated;
- unit, integration, and system tests pass;
- telemetry and alarms exist;
- RBAC and audit are enforced;
- failure behavior is tested;
- runbook entry exists;
- performance impact is measured;
- no new critical/high security finding.

## 8. Versioning

- Product: SemVer; dataplane and control plane versioned together.
- Protobuf/OpenAPI: major in path/package; additive within major.
- Config schema: versioned; migrations are explicit and reversible.
- VPP: pinned; upgrade requires ABI and regression validation.

## 9. Related documents

- `MODULE_BREAKDOWN.md`, `IMPLEMENTATION_ROADMAP.md`, `ACCEPTANCE_GATES.md`
- `../01-architecture/LANGUAGE_ALLOCATION.md`
- `../03-interfaces/`, `../10-decisions/`


## RADIUS named-group steering implementation

Implement the RADIUS Group Resolver inside the Rust `vrouter-subscriber` service. Store named groups with auth IP/port, accounting IP/port, secret/TLS references, transaction settings and a list of 802.1Q/QinQ VLAN match records. Resolve the group from trusted ingress attachment plus parsed VLAN stack before any Access-Request. Validate overlaps at candidate-config commit. Persist the selected group and config generation in session state; use the pinned accounting endpoint for all lifecycle records. Keep Filter-Id resolution in the global QoS/HQoS registry. No group selection or RADIUS I/O occurs in the C/C++ dataplane fast path. See `../02-subsystems/RADIUS_GROUP_STEERING.md`.
