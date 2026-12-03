# Performance Test Strategy

> Document ID: VROUTER-TS-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Objective

Execute the benchmark plan reproducibly and prevent performance regressions. Every result is tied to a
build, hardware, and configuration record.

## 2. Test levels

| Level | Frequency | Scope | Duration |
|---|---|---|---|
| Smoke | Every PR | 64 B/IMIX at 10% load, latency | 5 min |
| Regression | Nightly | B-01..B-14 on lab-hw | 2 h |
| Full | Release candidate | B-01..B-25 | 24 h |
| Soak | Release candidate | 72 h at 100K sessions | 72 h |

## 3. Tooling

| Tool | Use |
|---|---|
| TRex | Stateful/stateless traffic, IMIX, latency |
| Ixia/Spirent | Independent validation |
| `perf` | CPU cycles, cache misses, IPC |
| VPP `show node counters` | Per-node clocks/packet |
| Prometheus/VictoriaMetrics | DUT counters and CPU |
| `tc netem` | Delay/loss injection |
| FreeRADIUS | Auth load |
| `pgbench` | Database load (supporting) |

## 4. Procedure

1. Clean boot; verify no background jobs.
2. Apply benchmark configuration; record hash.
3. Warm-up 60 s; reset counters.
4. Run test for the specified duration; capture generator and DUT stats.
5. Repeat 3 times; compute median/p99.
6. Store artifacts with the record.
7. Compare to baseline; flag regressions > 5%.

## 5. Metrics

| Metric | Source |
|---|---|
| Throughput (Gbps, Mpps) | Generator + DUT |
| Loss | Generator, DUT drop counters |
| Latency/jitter | Generator timestamps |
| CPU per worker | `/proc/stat`, cgroup |
| Memory per process | RSS, hugepages |
| Queue depth/drops | VPP stats |
| Session counts | Subscriber API |
| Log rate/loss | Collector metrics |

## 6. Acceptance

Use `../05-performance/PERFORMANCE_REQUIREMENTS.md` and `BENCHMARK_PLAN.md`. A test passes only if:

- the target is met on the reference hardware;
- no counter anomaly (CRC, pause, drops) is unexplained;
- the result is reproducible within 5%;
- the benchmark record is complete.

## 7. Regression policy

- Baseline is the last release record on the same hardware.
- > 5% throughput regression or > 10% latency regression blocks release.
- A regression is investigated with `perf` and node counters before waiver.
- Waivers require architecture owner approval and a tracking issue.

## 8. Capacity and scaling tests

- Workers 8/16/24/32/36; plot throughput and latency.
- Sessions 1K/10K/50K/100K; plot memory and setup rate.
- NAT 100K/1M/4M; plot lookup latency and memory.
- Log 1K/10K/50K/100K events/s; plot lag and loss.
- Routes 10K/100K/1M/2M; plot convergence and memory.

## 9. Reporting

- One record per test ID and run.
- Dashboard with pass/fail, trend, and regression alerts.
- Release report summarizes verified vs. unverified targets.
- No unverified target is presented as achieved.

## 10. Related documents

- `../05-performance/BENCHMARK_PLAN.md`, `PERFORMANCE_REQUIREMENTS.md`
- `FAILURE_TEST_STRATEGY.md`
