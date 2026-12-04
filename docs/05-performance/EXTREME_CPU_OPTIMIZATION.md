# Extreme CPU Optimization and 28-Core Appliance Target

> Document ID: VROUTER-PF-006 | Version: 0.1.0-draft | Status: Owner target / feasibility pending
> Phase: 4 | Last updated: 2026-12-04

## 1. Objective

Design a 1RU 28-physical-core vRouter/vBNG/BRAS profile for 100,000 concurrent PPPoE/IPoE sessions,
40 Gbps ingress + 40 Gbps egress (80 Gbps aggregate), with <=10% sustained total-server CPU and
<=25% peak total-server CPU as owner-requested objectives. These are not measured results or promises.
The compact CPU topology is confirmed as 2 sockets x 14 physical cores per socket. The existing 56-core reference remains separate.

## 2. Metric definitions

The 28 physical cores are arranged as 2 sockets x 14 cores. 10% of all 28 cores is 2.8 core-equivalents; 25% is 7.0. Report total-server, per-core, per-process/
cgroup and per-worker CPU, effective frequency, thermal throttling, IRQ load and SMT state. A single
saturated worker hidden by a low average is a failure. Deadlock is not a CPU metric: require zero
deadlocks, permanent worker stalls, starvation and unbounded queues.

## 3. Packet-rate feasibility gate

At 40G in each direction, 64-byte frames plus 20 bytes preamble/SFD and IFG represent about
59.52 Mpps per direction, or 119.05 Mpps combined. At illustrative 2.7 GHz, 2.8 core-equivalents
provide only ~63.5 aggregate cycles per packet pass; 7 core-equivalents provide ~158.8. Recompute
using the exact CPU SKU and wire accounting. Full subscriber + FIB + NAT/CGNAT + firewall + bidirectional
QoS cannot be presumed to fit. Keep targets visible, benchmark every frame size and report infeasible
combinations honestly.

## 4. Mandatory hot-path engineering

VPP/DPDK vector and burst processing; one-pass parsing; fixed packet metadata; no per-packet heap
allocation, blocking I/O, database/RADIUS calls, synchronous log writes or global locks; per-worker
state and counters; NUMA-local mempools, queues and session tables; RSS/queue affinity; cache-line
alignment and false-sharing audits; batched statistics; pre-resolved immutable policy handles;
incremental checksums and validated NIC offloads; bounded queues and explicit backpressure; safe RCU
or equivalent reclamation. SIMD and lock-free structures require measured benefit and correctness
proofs, not slogans.

## 5. Core and NUMA placement

Exact placement depends on CPU SKU, socket count, NUMA nodes, PCIe root complexes, NIC placement,
memory channels and queue capabilities. Evaluate candidate 2 housekeeping + 3 control/service +
up to 23 dataplane cores, plus alternatives. This is an experiment, not an approved map. Keep Rust
control plane, RADIUS, database, telemetry, logging, API and config work off polling workers. Record
physical cores vs SMT siblings, IRQ/RCU affinity, VPP main/worker placement, hugepages and cross-NUMA
traffic.

## 6. Shared packet pipeline

Resolve subscriber identity once. Reuse compact metadata for VRF, subscriber, UP/DOWN QoS handles,
ASN class, firewall zone/decision, NAT binding and parsed tuple. No per-packet string lookups or
independent repeated classification. Stateful firewall slow path and new-flow creation must be bounded;
established-flow fast path must be separately measured.

## 7. Benchmark matrix

At 100K sessions and 40G each direction test 64, 128, 256, 512, 1024 and 1500-byte frames plus fixed
IMIX. Run IPv4/IPv6, PPPoE/IPoE, NAT44, CGNAT/PBA, UP policing, DOWN HQoS, stateless ACL, stateful
firewall only after approval, ASN classification, logging and telemetry separately and combined.
Measure Gbps per direction and aggregate, PPS, loss, latency/jitter, per-core/worker CPU, cycles and
instructions per packet, cache misses, memory bandwidth, queue depth/drops, context switches,
allocations, NUMA remote accesses, thermal/frequency data. Three runs and raw counters required.

## 8. Deadlock and overload

Inject worker stalls, control-plane crashes, route churn, CoA bursts, RADIUS delays, queue saturation,
log outage, memory pressure, NIC flaps and CPU contention. Require bounded queues, watchdogs, no
permanent starvation, no lock-order cycle and no forwarding worker waiting on an external service.

## 9. Status

Core topology: CONFIRMED (2 x 14 physical cores). Exact CPU SKU and complete 28-core BOM: OPEN. 100K + 40G/40G: UNVERIFIED. <=10% sustained and <=25% peak CPU: ASPIRATIONAL /
FEASIBILITY GATE. Zero deadlocks/stalls: REQUIRED, UNVERIFIED. No implementation authorization.

## 10. Related documents

- `CPU_BUDGET.md`, `PERFORMANCE_REQUIREMENTS.md`, `BENCHMARK_PLAN.md`
- `../04-dataplane/NUMA_DESIGN.md`, `../04-dataplane/PACKET_PIPELINE.md`
- `../02-subsystems/QOS.md`, `../02-subsystems/HQOS.md`


## 11. Confirmed socket topology

The owner confirmed 2 physical CPU sockets with 14 physical cores each. The CPU model/SKU and
microarchitecture are still unknown, so the illustrative 2.7 GHz cycle calculations in section 3
are not hardware-specific acceptance numbers. Recalculate cycles-per-packet using the selected
CPU's sustained all-core frequency under the real thermal/power envelope.

The 28-core denominator is physical cores, not SMT threads. Record SMT enabled/disabled and the
logical-to-physical map, but do not count SMT siblings as additional physical cores. The candidate
2 + 3 + up to 23 core split is not a final placement: 14-core-per-socket locality, NIC attachment,
NUMA memory channels and per-socket queue capacity determine the usable worker count.
