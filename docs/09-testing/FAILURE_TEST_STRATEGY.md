# Failure Test Strategy

> Document ID: VROUTER-TS-005 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Objective

Verify that every documented failure path behaves as specified, that forwarding is preserved where
promised, and that recovery is observable and bounded.

## 2. Failure matrix

| ID | Failure | Injection | Expected | Acceptance |
|---|---|---|---|---|
| F-01 | Config service crash | `kill -9` | Restart, reload running config, resume journal | <= 5 s, no config loss |
| F-02 | Routing service crash | `kill -9` | Restart, protocols re-establish, FIB reconcile | <= 5 s, forwarding preserved |
| F-03 | Subscriber service crash | `kill -9` | Restart, sessions restored, new auth paused | <= 5 s, existing traffic preserved |
| F-04 | Policy service crash | `kill -9` | Restart, NAT/QoS/ACL reconciled | <= 5 s, existing flows preserved |
| F-05 | API gateway crash | `kill -9` | Restart, clients retry | <= 5 s, forwarding unaffected |
| F-06 | Telemetry crash | `kill -9` | Restart, counters resync | <= 5 s, no forwarding impact |
| F-07 | Log collector crash | `kill -9` | Restart, spool drain, dedup | No forwarding impact, loss counted |
| F-08 | VPP worker crash | `kill -9` worker thread | Worker restart, queues reassigned | <= 2 s, traffic redistributed |
| F-09 | VPP process crash | `kill -9 vpp` | systemd restart, full reconcile | <= 60 s, 100K sessions restored |
| F-10 | NIC link down | Disable switch port | Link event, routes withdrawn, alarm | BFD <= 150 ms, reconvergence <= 1 s |
| F-11 | NIC flap | 100 flaps | Each flap reconverges | No stuck state |
| F-12 | RX queue exhaustion | Microburst | Drop, count, alarm | No worker stall |
| F-13 | Mempool exhaustion | Reduce pool in lab | Drop, count, alarm | No crash, recovery on drain |
| F-14 | Memory pressure | cgroup limit | Shed new sessions, preserve existing | No OOM kill of dataplane |
| F-15 | Disk full | Fill spool | Drop-oldest logs, block commits if audit WAL full | Forwarding continues, alarm |
| F-16 | RADIUS down | Stop server | New auth fails after retries, existing continue | Alarm, no session loss |
| F-17 | RADIUS slow | `tc netem` 5 s | Timeout/retry/failover | No forwarding impact |
| F-18 | PostgreSQL down | Stop service | Config writes fail, reads cached, accounting spooled | Forwarding continues |
| F-19 | Broker down | Stop service | Log spool, retry | No forwarding impact, loss counted |
| F-20 | ClickHouse down | Stop service | Broker retains, consumer lag | No forwarding impact |
| F-21 | NTP drift | Step clock | Monotonic timers unaffected, skew alarm | No session loss |
| F-22 | BGP peer down | Stop peer | Withdraw, reconverge | <= 3 s for 10K prefixes |
| F-23 | BGP malformed update | Send invalid NLRI | NOTIFICATION, reset | No crash |
| F-24 | OSPF/IS-IS auth failure | Wrong key | Adjacency down, alarm | No crash |
| F-25 | Config corruption | Corrupt checkpoint | Safe mode, last-known-good | Boot succeeds, alarm |
| F-26 | Audit chain break | Modify row | Verification fails, commits blocked | Alarm, evidence preserved |
| F-27 | Watchdog timeout | Hang service | Restart | <= 30 s |
| F-28 | Graceful shutdown | systemd stop | Drain, checkpoint, exit 0 | No session loss on restart |
| F-29 | Upgrade failure | Bad image | Rollback | <= 10 min, config intact |
| F-30 | Power loss | Pull power | Boot, checkpoint recovery | <= 120 s to first packet |

## 3. Injection tooling

| Tool | Use |
|---|---|
| `kill -9`, `systemctl stop` | Process failure |
| `tc netem` | Delay, loss, duplication |
| `iptables`/`nftables` | Block ports/protocols |
| Switch port disable | Link failure |
| cgroup memory/CPU limits | Resource pressure |
| `stress-ng` | CPU/memory/disk pressure |
| Fault-injection build flags | Allocate failures, assert paths |
| `chronyc makestep` | Clock jump |
| Power strip / VM reset | Power loss |

## 4. Observability during failure

For each test capture:

- service logs with correlation ID;
- health/ready state transitions;
- session count before/after;
- FIB/NAT/QoS reconciliation generation;
- drop and loss counters;
- alarm timeline;
- recovery duration.

## 5. Recovery criteria

| Metric | Target |
|---|---:|
| Control-plane service restart | <= 5 s |
| Worker restart | <= 2 s |
| Dataplane full restore | <= 60 s |
| Session loss on CP restart | 0 established sessions |
| Session loss on DP restart | 0 after restore (traffic outage during) |
| Config loss | 0 committed config |
| Log loss | <= 0.01% (counted) |
| Alarm accuracy | 100% of injected failures |

## 6. Soak and chaos

- 72-hour soak with 1% session churn and random process kills every 4 hours.
- Weekly chaos run: random link flap, service kill, DB restart, log outage.
- No memory growth slope > 1% per day.
- No unrecovered state after chaos ends.

## 7. Exit criteria

- All F-tests pass or have an approved waiver.
- Every failure has a runbook entry.
- Every alarm has a documented cause and remediation.
- Recovery is automated where specified; manual steps are documented.

## 8. Related documents

- `SYSTEM_TEST_STRATEGY.md`, `PERFORMANCE_TEST_STRATEGY.md`
- `../01-architecture/SYSTEM_ARCHITECTURE.md` section 8
- `../11-implementation/IMPLEMENTATION_ROADMAP.md`
