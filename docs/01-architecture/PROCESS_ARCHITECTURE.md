# Process Architecture

> Document ID: VROUTER-AR-005 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Process inventory

| Unit | Binary | User/group | Capabilities | Restart policy | Watchdog |
|---|---|---|---|---|---|
| `vrouter-hwprobe-preflight.service` | `vrouter-hwprobe --phase host` | `vrouter` | none; read-only sysfs/netlink | oneshot; fail closed | N/A |
| `vrouter-dp.service` | `vpp` + `vrouter-hwcap` plugin | `root` | `CAP_NET_ADMIN`, `CAP_SYS_NICE`, `CAP_IPC_LOCK`, `CAP_SYS_RESOURCE` | on-failure, 3 in 60 s | 5 s hardware watchdog |
| `vrouter-hwprobe.service` | `vrouter-hwprobe --phase runtime` | `vrouter` | none; VPP API socket read-only | on-failure, 5 in 60 s | 30 s |
| `vrouter-config.service` | `vrouter-config` | `vrouter` | none | on-failure, 5 in 60 s | 30 s |
| `vrouter-routing.service` | `vrouter-routing` | `vrouter` | none | on-failure, 5 in 60 s | 30 s |
| `vrouter-subscriber.service` | `vrouter-subscriber` | `vrouter` | none | on-failure, 5 in 60 s | 30 s |
| `vrouter-policy.service` | `vrouter-policy` | `vrouter` | none | on-failure, 5 in 60 s | 30 s |
| `vrouter-telemetry.service` | `vrouter-telemetry` | `vrouter` | none | on-failure, 5 in 60 s | 30 s |
| `vrouter-log.service` | `vrouter-log` | `vrouter` | none | on-failure, 5 in 60 s | 30 s |
| `vrouter-api.service` | `vrouter-api` | `vrouter` | none | on-failure, 5 in 60 s | 30 s |
| `postgresql.service` | PostgreSQL | `postgres` | none | on-failure | external |
| `clickhouse-server.service` | ClickHouse | `clickhouse` | none | on-failure | external |
| `redpanda.service` | Broker candidate (Redpanda; Kafka-compatible alternative) | `redpanda` | none | on-failure | external |
| `victoriametrics.service` | VictoriaMetrics | `victoriametrics` | none | on-failure | external |

`vrouter-dp` is the only privileged process. It runs with a minimal seccomp profile that permits the
syscalls DPDK/VPP require (mmap, ioctl on VFIO, epoll, futex, socket for the API, etc.).

## 2. Filesystem and socket layout

| Path | Owner | Mode | Purpose |
|---|---|---|---|
| `/etc/vrouter/` | root:vrouter | 0750 | Configuration, certificates, support matrix |
| `/var/lib/vrouter/` | vrouter:vrouter | 0750 | Checkpoints, spool, state |
| `/var/log/vrouter/` | vrouter:vrouter | 0750 | Local logs and audit export |
| `/run/vrouter/` | vrouter:vrouter | 0750 | Unix domain sockets and runtime files |
| `/run/vrouter/hwcaps-host.json` | vrouter:vrouter | 0640 | Host-only preflight snapshot; never sufficient alone for dataplane readiness |
| `/run/vrouter/hwcaps.json` | vrouter:vrouter | 0640 | Final host + VPP/DPDK hardware capability and qualification snapshot |
| `/run/vpp/api.sock` | root:vrouter | 0660 | VPP binary API |
| `/run/vpp/stats.sock` | root:vrouter | 0660 | VPP stats segment |
| `/dev/hugepages/` | root:root | 0755 | 1 GB hugepage mount |

Socket permissions are the first access-control layer. gRPC services additionally require a peer
credential check (SO_PEERCRED) and, where configured, mTLS.

## 3. Process dependency graph

```mermaid
flowchart TD
  HP0[vrouter-hwprobe host preflight] -->|approved BDF allow-list| DP[vrouter-dp / VPP]
  DP --> HCAP[vrouter-hwcap read-only plugin]
  HCAP --> HP1[vrouter-hwprobe runtime phase]
  HP1 -->|qualified device admission| DP
  DP -->|hardware-ready| CFG[vrouter-config]
  DB[(PostgreSQL)] --> CFG
  CFG --> RT[vrouter-routing]
  CFG --> SUB[vrouter-subscriber]
  CFG --> POL[vrouter-policy]
  CFG --> TEL[vrouter-telemetry]
  CFG --> LOG[vrouter-log]
  CFG --> API[vrouter-api]
  RT --> API
  SUB --> API
  POL --> API
  TEL --> API
  LOG --> API
  RT --> DP
  SUB --> DP
  POL --> DP
  TEL --> DP
  SUB --> RADIUS[External RADIUS]
  SUB --> DHCP[External DHCP scope or relay]
  LOG --> RP[(Broker)]
  RP --> CH[(ClickHouse)]
  TEL --> VM[(VictoriaMetrics)]
```

`vrouter-hwprobe` runs two modes from one Rust binary: host preflight before VPP and runtime
reconciliation after the read-only `vrouter-hwcap` plugin is available. VPP may expose its management
API while forwarding admission is held; only the final qualification decision enables production
ports. The probe never owns a NIC or changes its binding, firmware, link or queue configuration.

Startup order is enforced by systemd `After=`/`Requires=` and application readiness checks.
## 4. Upgrade and rollback

- The appliance uses an A/B image layout: `/opt/vrouter/current` and `/opt/vrouter/previous`.
- Upgrade procedure:
  1. Stage the new image and verify signature and SBOM.
  2. Run schema and compatibility checks against the running configuration.
  3. Enter maintenance window (config commits blocked, sessions preserved).
  4. Stop control-plane services in dependency order; keep `vrouter-dp` forwarding if the dataplane
     ABI is compatible.
  5. Switch image symlink, run migrations, start services, reconcile.
  6. Verify health gates; on failure, switch back and restart previous image.
- Dataplane ABI compatibility is checked before upgrade. If incompatible, a dataplane restart is
  required and the maintenance window includes a forwarding outage.
- Rollback target is 10 minutes (NFR-217); this is **provisional** until the mechanism below is
  validated. Session preservation is best-effort for control-plane-only upgrades and not guaranteed
  across dataplane ABI changes.

### 4.1 Upgrade mechanism and session impact

| Phase | Action | Session impact | Rollback point |
|---|---|---|---|
| Pre-check | Signature, SBOM, schema, ABI, capacity | None | Abort before maintenance |
| Drain | Block new sessions, stop config commits | Existing sessions continue | Resume old image |
| Checkpoint | Flush subscriber/NAT state to disk | Brief control-plane CPU spike | Restore checkpoint |
| Switch | Atomically swap A/B symlink | Control-plane pause; dataplane continues if ABI compatible | Swap symlink back |
| Migrate | Run schema migrations | None if backward-compatible | Reverse migration or restore |
| Start | Start services, reconcile from checkpoint | Sessions may re-authenticate if state stale | Previous image |
| Verify | Health gates, session count, route count, traffic | None if gates pass | Automatic rollback on failure |

Rules:

- A dataplane ABI change is a separate, explicitly scheduled outage; it is not hidden inside a
  control-plane upgrade.
- Session impact must be measured in the upgrade test: sessions preserved, re-authenticated, or lost.
- The 10-minute target is accepted only after the test records the mechanism, session impact, and
  rollback time on named hardware.
- If rollback cannot restore forwarding within the target, the upgrade is rejected.

## 5. Resource controls

| Process | CPU quota | Memory limit | I/O priority | Notes |
|---|---|---|---|---|
| `vrouter-dp` | dedicated cores | hugepages + 4 GB | realtime | no swap |
| `vrouter-config` | 1 core | 512 MB | normal | |
| `vrouter-routing` | 4 cores | 4 GB | normal | SPF and BGP scale |
| `vrouter-subscriber` | 4 cores | 8 GB | normal | 100K sessions |
| `vrouter-policy` | 2 cores | 4 GB | normal | NAT/QoS objects |
| `vrouter-telemetry` | 1 core | 2 GB | normal | counter aggregation |
| `vrouter-log` | 2 cores | 4 GB | best-effort | spool and export |
| `vrouter-api` | 2 cores | 2 GB | normal | TLS and RBAC |
| PostgreSQL | 4 cores | 16 GB | normal | shared_buffers tuned |
| ClickHouse | 4 cores | 16 GB | normal | log analytics |
| Broker (Redpanda candidate or Kafka-compatible) | 2 cores | 8 GB | normal | durable buffer, optional |

Limits are enforced by systemd cgroups v2. Exceeding a memory limit triggers a controlled restart, not
an OOM kill of the dataplane.

## 6. Privilege separation and seccomp

- `vrouter-dp`: no shell, no dynamic loading after start, no network namespace changes after init.
- Rust services: `NoNewPrivileges=true`, `ProtectSystem=strict`, `ProtectHome=true`,
  `PrivateTmp=true`, `RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6`, `SystemCallFilter=@system-service`.
- The API gateway has no filesystem write access outside its state directory.
- The log service has write access only to its spool and read access to the broker socket.
- No process other than `vrouter-dp` can open `/dev/vfio/*` or `/dev/hugepages/*`.

## 7. Health and supervision

Each service implements:

- `healthz`: process is alive and event loop responsive.
- `readyz`: dependencies satisfied and reconciliation generation matches config.
- `metrics`: Prometheus endpoint on UDS or loopback.
- `drain`: stop accepting new work, finish in-flight, checkpoint, exit 0.

`vrouter-telemetry` aggregates health and exposes `/api/v1/system/health`. A critical service failure
raises an SNMP trap and a web alarm. Repeated restarts trigger a safe-mode boot with last-known-good
configuration.

## 8. Logging and audit

- Application logs: structured JSON to stdout/journald, rotated and rate-limited.
- Audit logs: written by `vrouter-config` and `vrouter-api` to PostgreSQL with a hash chain; exported
  to `vrouter-log` for long-term retention.
- Dataplane logs: VPP syslog and plugin counters; no per-packet logging in the fast path.
- All timestamps are UTC RFC 3339 with nanosecond precision where available.

## 9. Related documents

- `SYSTEM_ARCHITECTURE.md`
- `../06-security/SECURITY_ARCHITECTURE.md`
- `../06-security/TRUST_BOUNDARIES.md`
- `../10-decisions/ADR-0019.md`
