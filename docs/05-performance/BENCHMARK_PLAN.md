# Benchmark Plan

> Document ID: VROUTER-PF-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Purpose

Define reproducible measurements for every performance claim. A benchmark record is valid only if it
includes hardware, firmware, software build, configuration, traffic profile, and raw results.

## 2. Test bed

```mermaid
flowchart LR
  TG[Traffic generator: TRex / Ixia] -->|100G| DUT[vRouter]
  DUT -->|100G| TG
  DUT -->|management| MGMT[Management host]
  DUT -->|RADIUS/DHCP| AUX[Aux services]
  DUT -->|telemetry| MON[Prometheus / VictoriaMetrics]
```

| Element | Requirement |
|---|---|
| Traffic generator | TRex on x86 with 2x100G, or Ixia/Spirent |
| DUT | Reference hardware, clean install, production build |
| Management | Out-of-band, no shared dataplane NIC |
| RADIUS | Local server with < 1 ms latency |
| Time sync | NTP on all hosts |
| Cabling | Known-good DAC/optics, no CRC errors |

## 3. Test cases

> **Audit note (2026-12-03):** the pps values below are corrected 100G line-rate arithmetic targets,
> not measurements. They remain unverified and are not acceptance criteria until Q-21 approves the
> benchmark model. See `../12-validation/TECHNICAL_RECOMMENDATIONS.md` section 3.2.

| ID | Test | Method | Pass criterion |
|---|---|---|---|
| B-01 | 64 B throughput (per port) | One port, one direction, 60 s | >= 148.81 Mpps per port; hardware-dependent, record per-port and aggregate separately |
| B-01A | 64 B throughput (aggregate) | All ports, both directions, 60 s | Measured separately from per-port; record raw counters |
| B-02 | 128 B throughput (per port) | Same | >= 84.46 Mpps per port |
| B-03 | 256 B throughput (per port) | Same | >= 45.29 Mpps per port |
| B-04 | 512 B throughput (per port) | Same | >= 23.50 Mpps per port |
| B-05 | 1024 B throughput (per port) | Same | >= 11.97 Mpps per port |
| B-06 | 1500 B throughput (per port) | Same | >= 8.22 Mpps per port |
| B-07 | 9000 B throughput (per port) | Same | >= 1.386 Mpps per port |
| B-08 | IMIX 1:1 throughput | 100G ingress + 100G egress, 5 min | 0.001% loss; state aggregate definition |
| B-09 | NAT44 throughput | IMIX 1:1 + 100K flows | 200 Gbps aggregate (100G in + 100G out) |
| B-10 | CGNAT/PBA throughput | IMIX 1:1 + 100K subscribers | 200 Gbps aggregate (100G in + 100G out) |
| B-11 | HQoS throughput | IMIX 1:1 + 4 classes + 100K subscribers | 200 Gbps aggregate, 5% accuracy |
| B-12 | CGNAT + logging | 50K events/s | Forwarding 200 Gbps aggregate, log loss <= 0.01% |
| B-13 | Latency | 50% load, IMIX | p99 <= 100 us |
| B-14 | Jitter | 50% load, IMIX | p99 <= 50 us |
| B-15 | Session ramp | 0 to 100K | <= 60 s |
| B-16 | Session churn | 2,000/s establish, 5,000/s teardown | 1 h, no leak |
| B-17 | 72-hour soak | 100K sessions, 1% churn, 50% load | 0 unexplained drops, memory slope ~0 |
| B-18 | BGP convergence | 10K prefixes, peer down | <= 3 s |
| B-19 | OSPF/IS-IS SPF | 10K nodes | <= 1 s |
| B-20 | Config commit | 10K objects | <= 10 s |
| B-21 | Control-plane restart | Kill -9 subscriber/routing | <= 5 s, no session loss |
| B-22 | Dataplane restart | Kill VPP | <= 60 s restore |
| B-23 | NIC link flap | 100 flaps | Reconvergence <= 1 s each |
| B-24 | RADIUS outage | Stop server | Existing sessions unaffected, alarm |
| B-25 | Log pipeline outage | Stop collector | Zero forwarding drops, loss counted |

## 4. Traffic profiles

| Profile | Composition |
|---|---|
| IMIX | 28% 64 B, 16% 128 B, 16% 256 B, 10% 512 B, 10% 1024 B, 20% 1500 B |
| Voice | 60% 64 B, 40% 128 B, UDP |
| Video | 70% 1500 B, 30% 512 B, UDP |
| Web | 50% 64 B, 30% 512 B, 20% 1500 B, TCP |
| Mixed | 25% each of the above |

Each record states the exact profile; results are not comparable across profiles.

### 4.1 Record fields

Every benchmark record includes: build hash, kernel/VPP/DPDK versions, CPU model and microcode, NIC
vendor/model/variant/PCI device ID/PMD/driver binding mode/PCIe generation and negotiated width/firmware,
port-rate class and negotiated link speed, port and direction map, frame size definition (with or
without preamble/IFG), IMIX seed, load percentage, duration, generator model, raw per-port counters,
per-stage DUT counters, and the three-run median/spread.

## 5. Configuration baseline

- No ACL/NAT/QoS unless the test enables it.
- RSS queues = worker count; one worker per physical core.
- Hugepages 12 GB; C-states limited; Turbo on.
- Session mix: 70% PPPoE, 30% IPoE; 50% dual-stack.
- NAT: PBA block 1024; 100K subscribers; 4M flows.
- QoS: 4 classes, 1 strict priority, 3 WFQ.
- Logging: PBA block events only unless B-12.
- Telemetry: 10 s interval.

Any deviation is recorded in the benchmark record.

## 6. Measurement methodology

1. Warm-up 60 s; discard.
2. Run 3 times; report median and p99 where applicable.
3. Capture counters before/after; compute loss from generator and DUT.
4. Record CPU per worker, memory per process, hugepage usage.
5. Record NIC xstats (CRC, drops, pause frames).
6. Verify no background jobs (backup, log rotation) during the run.
7. Store raw PCAP/stats with the record.

## 7. Benchmark record template

```yaml
record_id: BR-YYYYMMDD-NNN
date_utc: ...
build: {version, git_sha, vpp_version, dpdk_version}
hardware: {server_serial, cpu, memory, nic_vendor, nic_model, nic_pci_id, nic_pmd, nic_driver_mode, nic_firmware, nic_pcie_link, nic_numa_node, nic_port_speed_gbps, bios}
os: {distro, kernel}
config: {config_sha, profile_name}
test: {id, duration_s, packet_size, rate_gbps, pps}
results: {rx_pps, tx_pps, loss_pct, latency_p50_us, latency_p99_us, cpu_pct, memory_gb}
artifacts: {generator_log, dut_counters, pcap}
verdict: pass | fail | inconclusive
notes: ...
```

## 8. Failure injection

| Injection | Tool | Expected |
|---|---|---|
| Process kill | `kill -9` | systemd restart, reconciliation |
| NIC down | `ip link` / switch port disable | Link event, reconvergence |
| Packet loss | `tc netem` on aux link | Retransmit, alarm |
| Memory pressure | cgroup limit | Shed new work, preserve forwarding |
| Disk full | fill spool | Drop-oldest, alarm |
| RADIUS delay | `tc netem` | Timeout/retry behavior |
| Clock jump | `date`/chrony step | Monotonic timers unaffected, log skew alarm |

## 9. Reporting and gates

- A release candidate must have a benchmark record for B-01 to B-25 or an approved waiver.
- Results are published internally with hardware serial and build hash.
- Marketing may cite only "verified" records.
- Regressions > 5% versus the previous release block the release until explained.

## 10. Related documents

- `PERFORMANCE_REQUIREMENTS.md`, `CPU_BUDGET.md`, `MEMORY_BUDGET.md`, `SCALABILITY_MODEL.md`
- `../09-testing/PERFORMANCE_TEST_STRATEGY.md`
- `../09-testing/FAILURE_TEST_STRATEGY.md`

---

## 11. Compact 28-core / 40G-in + 40G-out benchmark suite

Add independent tests for 100K sessions at 40G ingress + 40G egress using 64, 128, 256, 512, 1024,
1500-byte frames and fixed IMIX. Repeat with PPPoE/IPoE, IPv4/IPv6, NAT44, CGNAT/PBA, UP ingress
policing, DOWN egress HQoS, stateless ACL, stateful firewall only after ADR approval, ASN classification,
logging and telemetry. Test each feature separately and the full combined profile.

Record throughput per direction and aggregate, PPS, loss, latency/jitter, total/per-core/per-worker
CPU, cycles/instructions per packet, cache misses, memory bandwidth, queue depth/drops, context
switches, allocations, NUMA remote accesses, frequency and thermal throttling. Three runs and raw
generator/DUT counters are required. 10% sustained and 25% peak CPU are separate verdicts; passing
throughput does not imply passing CPU.

At 40G each way, 64-byte frames plus 20 bytes preamble/SFD and IFG are approximately 119.05 Mpps
combined. At illustrative 2.7 GHz, 10% of 28 cores permits ~63.5 cycles per packet pass. Treat
minimum-frame full-feature testing as a mandatory feasibility gate. Inject worker stalls, control-plane
crashes, CoA storms, route churn, RADIUS delays, queue saturation, log outage, memory pressure and
NIC flaps; require zero deadlocks, permanent stalls or unbounded queues.


## 12. Confirmed compact CPU topology and benchmark record requirements

The compact appliance CPU topology is confirmed as **2 sockets x 14 physical cores = 28 physical
cores total**. This does not confirm the CPU SKU or platform BOM. For every compact-profile run,
capture exact CPU model/stepping/microcode; physical-core and SMT sibling map; socket/NUMA map;
BIOS NUMA/SNC mode, SMT state, Turbo/frequency policy, power limits and thermal state; memory DIMM
population/channels/speed per socket; each NIC PCI BDF, PCIe generation/width, firmware/driver/PMD,
root complex and NUMA node; and per-socket worker/IRQ/RCU allocation and RSS queue map.

Use compact-profile run identifiers separate from reference B-01..B-25, for example C28-01 onward.
The compact load is 40G ingress + 40G egress and 100K sessions; do not reuse the reference 100G +
100G pass criterion. Every result states 40G per direction, 80G aggregate, packet size, wire-overhead
convention and PPS per direction/combined.

The <=10% sustained and <=25% peak objectives are separate outcomes. A run fails the CPU objective
if total CPU passes but one worker/socket is saturated, queue drops rise, or forwarding loses packets.
Report 2.8 and 7.0 core-equivalents as aggregate budgets. A 64-byte full-feature result is a required
feasibility gate, not an assumed target. Include feature-isolation runs and the fully combined
PPPoE/IPoE + NAT/CGNAT + UP policing + DOWN HQoS + ACL + ASN classification + logging/telemetry
workload. Stateful firewall is included only if ADR-0024 is approved before the test.


## 13. NIC vendor and speed-class qualification

The hardware matrix covers standard Intel and NVIDIA/Mellanox DPDK Ethernet adapters at 10G, 25G,
40G, 100G, 200G and 400G port-rate classes. The benchmark lab must maintain separate records for
each exact SKU and each tested port mode. A 400G ConnectX result does not qualify an Intel NIC or a
different ConnectX variant; likewise, an E830 200G result does not qualify an E810 or an unrelated
200G adapter.

For every candidate, record PMD (`ixgbe`, `i40e`, `ice` or `mlx5` as applicable), DPDK/VPP
release, firmware/NVM/DDP, kernel/RDMA driver, driver binding mode, PCIe negotiated generation/width,
NUMA/root-complex placement, queue/RSS/offload configuration and optic/DAC. Test RX-only, TX-only
and full-duplex independently at each supported link mode. A port-rate class is not a vRouter
throughput guarantee; full feature-set performance remains benchmark-dependent.
