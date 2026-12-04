# Performance Requirements

> Document ID: VROUTER-PF-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Status of every number

All values in this document are **engineering targets**, not measured results. Each row has a
verification status. A target becomes "verified" only when a benchmark record from
`BENCHMARK_PLAN.md` is attached and reproducible on named hardware.

## 2. Reference hardware

| Component | Baseline |
|---|---|
| Server | Dell PowerEdge R640, 1RU |
| CPU | 2 x Intel Xeon Platinum 8280 (28 cores each, 56 cores total, SMT off for workers) |
| Memory | 128 GB DDR4-2933; exact DIMM population must be recorded (8 x 16 GB is 4 channels/socket; 12 x 16 GB is 192 GB at 6 channels/socket) |
| NIC | 2 x 100G; exact model, port count, slot/NUMA map and firmware must match the validated support matrix (E810 / ConnectX-6 variants) |
| Storage | 2 x NVMe SSD, RAID-1 |
| BIOS | Performance profile, Turbo on, C-states limited |
| OS | Debian 13, kernel 6.x, VPP 24.10, DPDK 24.11 |

If the actual hardware differs, the acceptance matrix must be re-baselined; results are not portable
across NIC or CPU generations without a new record. The reference configuration is a measurement
baseline, not a minimum deployment requirement. Minimum sizing is determined by a separate study
(see `../01-architecture/HARDWARE_ABSTRACTION.md` section 8.1).

## 3. Throughput definitions

| Term | Definition |
|---|---|
| 200 Gbps aggregate | 100 Gbps ingress + 100 Gbps egress summed across all ports, L3 forwarding, fixed bidirectional IMIX 1:1 profile |
| Bidirectional IMIX 1:1 | The same IMIX packet mix in both directions, with a 1:1 packet ratio between ingress and egress |
| Full-duplex 2 x 100G | 200 Gbps per direction, 400 Gbps aggregate; stretch target, not a v1 requirement |
| Per-port 64 B | One port, one direction, 64 B frames; hardware-dependent target, not a guarantee |
| Aggregate 64 B | All ports, both directions, 64 B frames; measured and recorded separately from per-port |

All throughput records must state which definition applies. A 200 Gbps aggregate result does not imply
100 Gbps per port in both directions, and a per-port result does not imply aggregate line rate.

### 3.1 Measurement methodology

| Element | Requirement |
|---|---|
| Traffic generator | TRex/Ixia/Spirent; state model and version recorded |
| Ports and directions | List every port, speed, and direction; state whether symmetric |
| Frame size | Exact L2 frame size including overhead; state whether preamble/IFG counted |
| IMIX | Fixed profile from `BENCHMARK_PLAN.md`; record seed and packet count |
| Load | Percentage of line rate; ramp and steady-state duration |
| Loss definition | Generator RX vs DUT TX, per port and per direction |
| Latency | External generator timestamps, not in-VPP counters |
| Counters | DUT per-stage counters and NIC counters captured before/after |
| Duration | At least 60 s for throughput, 5 min for IMIX, 24 h for loss |
| Repeatability | Three runs; report median and spread |

## 4. Throughput acceptance matrix

| Test | Packet size / mix | Target rate | Target pps | Loss | Status |
|---|---|---|---:|---:|---|
| T-01 | 64 B | 100 Gbps per port per direction (hardware-dependent) | 148.81 Mpps | <= 0.001% | Unverified |
| T-01A | 64 B | Aggregate across all ports, both directions; measured separately | measured | <= 0.001% | Unverified |
| T-02 | 128 B | 100 Gbps per port per direction (hardware-dependent) | 84.46 Mpps | <= 0.001% | Unverified |
| T-03 | 256 B | 100 Gbps per port per direction (hardware-dependent) | 45.29 Mpps | <= 0.001% | Unverified |
| T-04 | 512 B | 100 Gbps per port per direction (hardware-dependent) | 23.50 Mpps | <= 0.001% | Unverified |
| T-05 | 1024 B | 100 Gbps per port per direction (hardware-dependent) | 11.97 Mpps | <= 0.001% | Unverified |
| T-06 | 1500 B | 100 Gbps per port per direction (hardware-dependent) | 8.22 Mpps | <= 0.001% | Unverified |
| T-07 | 9000 B | 100 Gbps per port per direction (hardware-dependent) | 1.386 Mpps | <= 0.001% | Unverified |
| T-08 | IMIX 1:1 | 200 Gbps aggregate (100G in + 100G out) | measured | <= 0.001% | Unverified |
| T-09 | IMIX + NAT44 | 200 Gbps aggregate (100G in + 100G out) | measured | <= 0.001% | Unverified |
| T-10 | IMIX + CGNAT/PBA | 200 Gbps aggregate (100G in + 100G out) | measured | <= 0.001% | Unverified |
| T-11 | IMIX + HQoS (4 classes) | 200 Gbps aggregate (100G in + 100G out) | measured | <= 0.001% | Unverified |
| T-12 | IMIX + CGNAT + logging | 200 Gbps aggregate (100G in + 100G out) | measured | <= 0.001%; log loss <= 0.01% | Unverified |
| T-13 | IMIX + 100K sessions | 100 Gbps aggregate (50G in + 50G out) | measured | <= 0.001% | Unverified |
| T-14 | Bidirectional IMIX 1:1 | 200 Gbps aggregate (100G in + 100G out) | measured | <= 0.001% | Unverified |
| T-15 | Mixed 64/512/1500 | 200 Gbps aggregate (100G in + 100G out) | measured | <= 0.001% | Unverified |

IMIX profile: 28% 64 B, 16% 128 B, 16% 256 B, 10% 512 B, 10% 1024 B, 20% 1500 B by packet count
(adjustable, but fixed for a benchmark record).

> **Audit warning (2026-12-03):** the pps targets for 128 B through 9000 B are inconsistent with
> 100G line-rate arithmetic. See `../12-validation/TECHNICAL_RECOMMENDATIONS.md` section 3.2. Do not use
> the current pps values as acceptance criteria until Q-21 is approved and the table is corrected.

## 5. Latency, jitter, and loss

| Metric | Target | Conditions |
|---|---:|---|
| Latency p50 | <= 50 us | 50% load, IMIX, no QoS congestion |
| Latency p99 | <= 100 us | 50% load |
| Latency p99.9 | <= 250 us | 50% load |
| Jitter p99 | <= 50 us | 50% load |
| Loss | <= 0.001% | 24 h at 50% load |
| Loss under burst | <= 0.01% | 1 ms microburst at 2x average |
| Reordering | 0 | Per flow |

Latency is measured at the external traffic generator, not inside VPP.

## 6. Session performance

| Metric | Target | Conditions |
|---|---:|---|
| Concurrent sessions | 100,000 | Dual-stack PPPoE/IPoE mix |
| Session establishment | >= 2,000/s | RADIUS local, no artificial delay |
| Session teardown | >= 5,000/s | Admin/CoA |
| 100K ramp | <= 60 s | From empty to 100K active |
| 72-hour soak | 0 unexplained drops | Continuous churn at 1% |
| Session recovery after CP restart | <= 5 s | No established session loss |
| Session recovery after DP restart | <= 60 s | 100K sessions restored |
| RADIUS auth rate | >= 5,000/s | With 1 ms server latency |

## 7. Routing performance

| Metric | Target |
|---|---:|
| IPv4 routes | 2,000,000 |
| IPv6 routes | 1,000,000 |
| BGP peers | 256 |
| BGP convergence, 10K prefixes | <= 3 s |
| OSPF/IS-IS SPF, 10K nodes | <= 1 s |
| BFD detection | <= 150 ms |
| FIB programming | 10,000 routes/s |
| ECMP next hops | 64 |

## 8. NAT performance

| Metric | Target |
|---|---:|
| Concurrent NAT sessions | 4,000,000 |
| New mappings | 200,000/s |
| PBA block allocations | 2,000/s |
| DET44 resolutions | 1,000,000/s |
| NAT log events | 50,000/s (PBA), 5,000/s (DET44) |
| NAT table lookup | < 100 ns |

## 9. QoS performance

| Metric | Target |
|---|---:|
| Subscriber hierarchies | 100,000 |
| Classes per subscriber | 4 |
| Queues | 400,000 |
| Shaping accuracy | <= 5% at >= 1 Gbps; <= 10% below |
| Scheduler overhead | <= 15% throughput vs no QoS |
| Policy swap | <= 100 ms per subscriber, zero loss |

## 10. Control-plane and management

| Metric | Target |
|---|---:|
| Config commit, 10K objects | <= 10 s |
| REST read latency p99 | <= 100 ms |
| REST write latency p99 | <= 500 ms |
| Telemetry sample interval | 1-60 s, configurable |
| SNMP walk, 10K interfaces | <= 30 s |
| CLI command latency p99 | <= 200 ms |
| Audit query, 30 days | <= 5 s for indexed query |

## 11. Resource ceilings

| Resource | Target at 100K sessions + 1M routes + 1M NAT |
|---|---:|
| vRouter runtime memory (excl. analytics DB) | <= 64 GB |
| Total appliance memory incl. DB | <= 96 GB (128 GB installed) |
| Dataplane CPU at 70% load | <= 70% of worker cores |
| Control-plane CPU steady state | <= 6 cores |
| Log spool disk | <= 100 GB |
| Boot to first packet | <= 120 s |

## 12. Failure and recovery

| Scenario | Target |
|---|---:|
| Control-plane process crash | <= 5 s restart, no session loss |
| Dataplane process crash | <= 60 s full restore, traffic outage |
| Worker crash | <= 2 s, traffic redistributed |
| NIC link down | BFD <= 150 ms, reconvergence <= 1 s |
| RADIUS outage | New auth fails after retries; existing sessions unaffected |
| DB outage | Forwarding unaffected; writes degraded |
| Log pipeline outage | Zero forwarding impact; loss counter |
| Upgrade rollback | <= 10 minutes |

## 13. Verification rules

1. Every target has a corresponding test case in `BENCHMARK_PLAN.md` or `../09-testing/`.
2. A result is valid only with hardware serial, firmware, software build hash, and configuration.
3. Results are reported as median of 3 runs plus p99 where applicable.
4. No marketing claim may cite a target as achieved without a linked benchmark record.
5. If a target is missed, the gap is recorded in the readiness report; it is not silently removed.

## 14. Related documents

- `CPU_BUDGET.md`, `MEMORY_BUDGET.md`, `BENCHMARK_PLAN.md`, `SCALABILITY_MODEL.md`
- `../09-testing/PERFORMANCE_TEST_STRATEGY.md`

---

## 15. Compact 28-core / 80G aggregate profile (unverified)

| Metric | Objective | Status |
|---|---:|---|
| Physical cores | 28 | Exact CPU SKU/BOM open |
| Concurrent subscriber sessions | 100,000 | Unverified |
| Ingress + egress | 40G + 40G | Unverified |
| Combined throughput | 80 Gbps aggregate | Unverified |
| Sustained total-server CPU | <=10% (2.8 core-equivalents) | Aspirational feasibility gate |
| Peak total-server CPU | <=25% (7 core-equivalents) | Aspirational feasibility gate |
| Deadlocks/permanent worker stalls | 0 | Required, unverified |

The complete combined workload must state PPPoE/IPoE, IPv4/IPv6, NAT/CGNAT/PBA, subscriber UP
policing, DOWN HQoS, ACL/stateful firewall (only if approved), ASN classification, logging and
telemetry enablement. CPU is reported total-server, per-core and per-worker. A low average cannot hide
a saturated worker.

At 40G each direction, minimum 64-byte frames plus 20 bytes preamble/SFD and IFG imply about
119.05 Mpps combined. At illustrative 2.7 GHz, 10% CPU across 28 cores gives about 63.5 aggregate
cycles per packet pass. This is a feasibility warning, not a guarantee. See
`EXTREME_CPU_OPTIMIZATION.md`; packet-size-specific results are mandatory.


## 11. Compact appliance hardware profile (owner clarification)

The compact profile is **28 physical cores total: 2 CPU sockets x 14 physical cores per socket**.
This is distinct from the 56-core R640 reference platform in section 2. Exact CPU model/SKU,
memory population, SMT setting, NIC model, PCIe slot/root-complex and port-to-NUMA mapping remain
unconfirmed and must be captured in each benchmark record. Do not treat the reference Xeon Platinum
8280 configuration as the compact CPU SKU.

Compact-profile target: 100,000 concurrent PPPoE/IPoE sessions with 40 Gbps ingress plus 40 Gbps
egress (80 Gbps aggregate). Requested CPU objectives are <=10% sustained (2.8 physical
core-equivalents across all 28 cores) and <=25% peak (7.0 core-equivalents). These are aspirational
owner targets and feasibility gates, not measured acceptance results. Report total CPU, per-socket
CPU, per-physical-core CPU, per-worker CPU and effective frequency.

Do not merge this profile with NFR-201's separate 200 Gbps reference target. The compact profile is
40G + 40G; the reference profile is 100G + 100G aggregate IMIX. Each requires its own benchmark ID,
BOM, frame accounting and acceptance record. Minimum-frame 64-byte tests remain an explicit
feasibility gate; no line-rate claim follows from an IMIX result.
