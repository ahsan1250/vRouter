# Technical Recommendations for Open Engineering Decisions

> Document ID: VROUTER-VAL-004 | Version: 0.2.0 | Status: Technical rationale; 2026-12-05 G0 decisions recorded in OPEN_QUESTIONS and ADR-0025/0026
> Phase: 4 | Last updated: 2026-12-05

This document supports `OPEN_QUESTIONS.md` (VROUTER-VAL-003). It records the technical investigation
behind the engineering and hybrid decisions. **Recommendations are proposals, not approvals.** No
performance number in this document is a measured product result.

**2026-12-05 update.** G0 passed with waivers W-01..W-04. The owner decisions for Q-05, Q-08, Q-10,
Q-14, Q-22, Q-23 and Q-24 are recorded in `OPEN_QUESTIONS.md`, `ADR-0025` and `ADR-0026`; Q-30 is
reclassified to G7. The analysis below remains technical rationale, not an additional approval.

## 1. Evidence rules

| Evidence class | Use in this document |
|---|---|
| Repository requirements, ADRs, subsystem designs | Authoritative for intended architecture |
| Vendor datasheets and manuals | Authoritative for hardware interfaces and limits |
| DPDK release notes and performance reports | Reference evidence, not vRouter measurements |
| Field reports and forums | Corroborating only; never acceptance evidence |
| vRouter benchmark records | None exist yet |

A recommendation becomes a decision only when the named owner approves it in `OPEN_QUESTIONS.md` or a
superseding ADR. A vendor "line rate" claim is not a vRouter result.

## 2. IPv6 core architecture (Q-11, Q-19, Q-20, Q-29)

### 2.1 Mandatory native dual-stack capability set

Native IPv6 is a core requirement, not a NAT64/DNS64/464XLAT feature. The following must be treated as
first-class v1 capabilities:

| Capability | Current coverage | Gap to close |
|---|---|---|
| IPv6 forwarding, ND, RA, DAD | `02-subsystems/IPV6.md` sections 3 and 7 | Scale and attack tests for ND/RA/DAD |
| PPPoE IPv6CP | `02-subsystems/PPPOE.md`, FR-202 | Dual-stack lifecycle and failure tests |
| IPoE DHCPv6 | `02-subsystems/DHCP.md`, FR-205 | DHCPv6-only and dual-stack matrix |
| DHCPv6 IA_NA and IA_PD | `02-subsystems/DHCP.md`, IPV6.md | PD pool exhaustion, route lifecycle, renumbering |
| IPv6 routing (BGP, OSPFv3, IS-IS) | `02-subsystems/IPV6.md`, FR-102/103/104 | IPv6 convergence and scale records |
| IPv6 subscriber management | `02-subsystems/IPV6.md` section 4 | Per-family accounting under combined load |
| IPv6 ACL, uRPF, QoS | IPV6.md section 7, FR-503/504 | IPv6 ACL/QoS performance and correctness |
| RADIUS IPv6 attributes/accounting | `02-subsystems/RADIUS.md` | Explicit attribute and accounting test matrix |
| IPv6 session lifecycle | PPPoE/IPoE/IPv6 docs | Dual-stack partial-failure and restart tests |

### 2.2 Transition features are separate features

| Feature | Role | Separate acceptance | Separate logging | Separate performance |
|---|---|---|---|---|
| NAT64 (RFC 6146) | IPv6-to-IPv4 translation | Conformance and pool exhaustion | NAT64-tagged mapping records | NAT64 throughput and session scale |
| DNS64 (RFC 6147) | AAAA synthesis | Resolver behavior and failure | DNS64 failure counters | Query rate and cache behavior |
| 464XLAT (RFC 6877) | CLAT on CPE, PLAT/NAT64 on vRouter | End-to-end IPv4-only app | CLAT/PLAT correlation | Combined with CGNAT/NAT64 |

`ADR-0022` already selects native dual-stack core plus a bounded transition subset. The missing work is
feature-level requirements, logging schema, failure behavior, and acceptance tests. Do not collapse the
transition subset into the native IPv6 core, and do not restrict IPv6 to the transition subset.

### 2.3 Recommendation

1. Approve native dual-stack IPv6 as a mandatory v1 architecture requirement.
2. Create separate requirements and acceptance records for NAT64, DNS64, and 464XLAT.
3. Add an IPv6 conformance and scale suite covering ND/RA/DAD, IPv6CP, DHCPv6/PD, IPv6 routing, ACL/QoS,
   per-family accounting, and dual-stack restart.
4. Add RADIUS IPv6 attribute and accounting cases to the vendor interoperability matrix.
5. Do not claim IPv6 completeness until the suite passes on named hardware.

### 2.4 Trade-offs and risks

- Native dual-stack increases test matrix size and per-family state, but restricting IPv6 to transition
  mechanisms would require rework and would fail native IPv6 operators.
- Transition features add logging and performance scope; keep them separately gated so a NAT64 delay
  does not block native IPv6.

## 3. Performance measurement model (Q-06, Q-07, Q-21)

### 3.1 Definitions

| Term | Definition |
|---|---|
| Unidirectional | Traffic offered in one direction only; state the port and direction |
| Bidirectional | Symmetric traffic in both directions with the same packet profile |
| Aggregate | Sum of all measured ports and directions; state whether full-duplex or sum of unidirectional |
| Per-port | One named port; state whether one direction or both |
| 100G per port per direction | One port can carry 100 Gbps in each direction simultaneously; this is not the same as two ports at 100G each |
| Packet size | L2 frame size including Ethernet header and FCS; state whether preamble/IFG are included in the rate calculation |
| Offered load | Percentage of line rate at the generator; state ramp and steady-state duration |
| Zero-loss throughput | Highest offered load with loss at or below the stated threshold |
| Latency | External generator timestamp, not an in-VPP counter |
| Jitter | Packet delay variation at the external generator |
| Loss | Generator RX versus DUT TX per port and direction; state whether CRC/align errors are included |

### 3.2 Packet-size arithmetic

Line-rate packet rate is `rate_bps / ((frame_bytes + 20) * 8)` when 20 bytes of preamble/IFG are
included. The following values are theoretical references, not measurements:

| L2 frame | 100G Mpps | 200G Mpps | Note |
|---:|---:|---:|---|
| 64 | 148.81 | 297.62 | Minimum Ethernet frame |
| 128 | 84.46 | 168.92 | |
| 256 | 45.29 | 90.58 | |
| 512 | 23.50 | 46.99 | |
| 1024 | 11.97 | 23.95 | |
| 1500 | 8.22 | 16.45 | L2 frame; 1518 with VLAN tag gives 8.13 |
| 9000 | 1.386 | 2.772 | Jumbo |

Before this audit, the `PERFORMANCE_REQUIREMENTS.md` target pps values for 128 B through 9000 B were
not consistent with these line-rate calculations (for example, 74.4 Mpps at 128 B and 6.35 Mpps at
1500 B). Both performance tables were corrected to the values above. They remain unverified targets,
not measurements, until Q-21 is approved.

### 3.3 Required independent benchmarks

Each row is a separate benchmark; results are not interchangeable.

| ID | Scope | Direction | Traffic | Features under test | Primary metric |
|---|---|---|---|---|---|
| P-01 | IPv4 L3, per-port | Unidirectional | 64/128/256/512/1024/1500/9000 B | None | Gbps, Mpps, loss |
| P-02 | IPv6 L3, per-port | Unidirectional | Same sizes | None | Gbps, Mpps, loss |
| P-03 | IPv4 L3, per-port | Bidirectional | Same sizes | None | Gbps each way, loss |
| P-04 | IPv6 L3, per-port | Bidirectional | Same sizes | None | Gbps each way, loss |
| P-05 | IPv4/IPv6 aggregate | Bidirectional | IMIX 1:1 | None | Aggregate Gbps, loss |
| P-06 | IPv4/IPv6 aggregate | Unidirectional | IMIX | None | Aggregate Gbps, loss |
| P-07 | NAT44/NAPT | Bidirectional | IMIX + 100K flows | NAT44/NAPT | Gbps, Mpps, loss |
| P-08 | CGNAT/PBA | Bidirectional | IMIX + 100K subscribers | PBA | Gbps, Mpps, loss, log loss |
| P-09 | DET44 | Bidirectional | IMIX + 100K subscribers | DET44 | Gbps, Mpps, loss, resolution rate |
| P-10 | ACL | Bidirectional | IMIX | IPv4/IPv6 ACL | Gbps, Mpps, loss |
| P-11 | QoS/HQoS | Bidirectional | IMIX + 4 classes + 100K subscribers | Shaping/policing | Gbps, accuracy, latency |
| P-12 | Subscriber scale | Bidirectional | IMIX | 100K PPPoE/IPoE, dual-stack | Gbps, loss, session state |
| P-13 | Combined workload | Bidirectional | IMIX | NAT + QoS + 100K subscribers + accounting | Gbps, loss, CPU, latency |
| P-14 | Logging impact | Bidirectional | IMIX | PBA logging and optional per-flow | Gbps, log loss, CPU |
| P-15 | Latency/jitter/loss | Bidirectional | IMIX at 50% load | None and combined | p50/p99/p99.9, jitter, loss |
| P-16 | 72-hour soak | Bidirectional | IMIX at 50% load | 100K sessions, churn | Loss, memory slope, alarms |

### 3.4 Measurement boundaries

Every record must state:

1. Generator model, port, and direction.
2. DUT ingress and egress ports; whether the same port pair is used for both directions.
3. L2 frame size; whether preamble/IFG are included in the rate calculation.
4. Offered load, ramp, warm-up, and steady-state duration.
5. Loss definition and counter sources.
6. Latency/jitter measurement point (external generator only).
7. Hardware serial, CPU microcode, BIOS, NIC model/SKU, PCIe link speed/width, firmware, driver, DPDK
   and VPP versions.
8. Configuration hash and feature set.
9. Three runs; median and spread; raw counters and PCAP artifacts.

### 3.5 Findings

- The current matrix does not separate unidirectional, bidirectional, and aggregate results.
- IPv4 routing and IPv6 routing are not separate benchmark rows.
- Combined NAT + QoS + subscriber + accounting is not a benchmark row.
- The pps targets are arithmetically inconsistent with 100G line rate.
- DPDK reference reports for 2 x 100G adapters show 64 B zero-loss throughput well below 200G line rate:
  Intel E810-2CQDA2 at 228.56 Mpps (76.8% of 297.62 Mpps) and NVIDIA ConnectX-6 Dx at 213.91 Mpps
  (71.88%). At 128 B the same reports show 90.15% and 84.75%; at 256 B and above they reach line rate.
  These are `l3fwd` results on vendor test platforms, not vRouter results. They are an upper-bound
  warning, not a product claim.
- A single PCIe Gen3 x16 slot carries about 15.75 GB/s per direction. One 100G port at full duplex needs
  12.5 GB/s per direction and fits; two 100G ports at full duplex need 25 GB/s per direction and do not
  fit in one Gen3 x16 slot. A 200 Gbps aggregate (100G in + 100G out) needs 12.5 GB/s per direction and
  fits. The exact R640 BOM therefore changes what "2 x 100G" means.

### 3.6 Recommendation

1. Adopt the benchmark matrix in section 3.3 as the proposed model; do not approve it until Q-21.
2. Correct the pps arithmetic before using any target as an acceptance criterion.
3. Report per-port, bidirectional, and aggregate results separately; never use "line rate" without the
   packet size, direction, and port count.
4. Treat 64 B and 128 B results as hardware- and feature-dependent; do not promise 100G per port or
   200G aggregate at 64 B.
5. Require a benchmark record before any performance claim.

### 3.7 Trade-offs and risks

- A larger matrix costs lab time but prevents ambiguous acceptance.
- Per-port and aggregate tests can disagree; reporting both is the only honest approach.
- Combined workloads will be lower than bare L3; that is expected and must be measured, not inferred.

## 4. Hardware platform and NIC validation (Q-08, Q-14, Q-22, Q-30)

### 4.1 Dell PowerEdge R640 facts

| Item | Finding | Consequence |
|---|---|---|
| PCIe slots | Up to 3 x PCIe Gen3 x16 slots, plus a dedicated x8 NDC and x8 storage slot | Gen4 NICs train at Gen3; slot/riser choice matters |
| CPU | 2 x Intel Xeon Scalable, up to 28 cores per socket, 6 memory channels per socket, 48 PCIe 3.0 lanes per CPU | Reference CPU must be named correctly |
| Memory | 24 DIMM slots, 6 channels per CPU, up to 2 DIMMs per channel | 128 GB is not automatically a 6-channel population |
| Reference CPU before correction | "Xeon Gold 8280" at 2.4 GHz | Incorrect: 8280 is Xeon Platinum, 2.7 GHz base; corrected in performance and hardware docs |
| "2 x 100G" | Ambiguous: two single-port NICs or one dual-port NIC | Different PCIe and NUMA outcomes |

The reference platform corrections applied in this audit must be reflected in every benchmark record:

- `Xeon Gold 8280` -> `Xeon Platinum 8280` (28 cores, 2.7 GHz base, 205 W, 6 channels, PCIe 3.0).
- `2.4 GHz` -> `2.7 GHz`; recompute cycle budgets.
- 128 GB must state the DIMM population. 8 x 16 GB gives 128 GB at 4 channels per socket; 12 x 16 GB
  gives 192 GB at 6 channels per socket. The two are not equivalent for memory bandwidth.
- "2 x 100G" must state whether it is two single-port NICs (one per CPU) or one dual-port NIC (both
  ports on one CPU).

### 4.2 PCIe bandwidth arithmetic

| Link | Per-direction bandwidth | Equivalent | Consequence |
|---|---:|---:|---|
| PCIe 3.0 x16 | 15.75 GB/s | ~126 Gbps | One 100G full-duplex port fits; two do not |
| PCIe 4.0 x16 | 31.5 GB/s | ~252 Gbps | Two 100G full-duplex ports fit |
| 100G full duplex | 12.5 GB/s each way | 200 Gbps total | Fits Gen3 x16 |
| 2 x 100G full duplex | 25 GB/s each way | 400 Gbps total | Does not fit one Gen3 x16 slot |
| 200G aggregate (100G in + 100G out) | 12.5 GB/s each way | 200 Gbps total | Fits Gen3 x16 |

E810 and ConnectX-6 are PCIe 4.0 x16 devices that are backward compatible with PCIe 3.0. On an R640 they
will negotiate Gen3 x16. A vendor "full line rate" statement must be qualified by port count, direction,
and platform; it is not evidence for two ports at full bidirectional rate on one Gen3 slot.

### 4.3 Candidate NIC matrix

| Family | Candidate model | Ports | Host interface | DPDK PMD | Current status |
|---|---|---|---:|---|---|
| Intel E810 | E810-CQDA2 | 2 x 100G | PCIe 4.0 x16 (Gen3 compatible) | `ice` | Candidate; exact SKU/firmware/driver/DPDK validation required |
| Intel E810 | E810-2CQDA2 | 2 x 100G | PCIe 4.0 x16 (Gen3 compatible) | `ice` | Candidate; vendor performance reports exist, not vRouter |
| NVIDIA/Mellanox | ConnectX-6 Dx MCX623106AN-CDAT | 2 x 100G | PCIe 4.0 x16 (Gen3 compatible) | `mlx5` | Candidate; exact firmware/driver/DPDK validation required |
| NVIDIA/Mellanox | ConnectX-6 Lx | 2 x 25G | PCIe 4.0 x8/x16 | `mlx5` | Candidate for 25G configurations |
| Intel | X710/XXV710 | 2 x 10G/25G | PCIe 3.0 x8 | `i40e`/`iavf` | Limited; validation required |

DPDK 24.11 documents `ice` and `mlx5` support for these families. Dell's telecom compatibility matrix
lists E810 and ConnectX-6 Dx for R640-family deployments with validated firmware, but that is not a
vRouter DPDK/VPP validation.

### 4.4 Required validation record

Each supported configuration must record:

- exact server model, BIOS, CPU SKU, microcode, DIMM population and speed;
- exact NIC model/SKU, PCIe slot/riser, link speed and width, NUMA node;
- NIC firmware, kernel driver, DPDK PMD and version, VPP version;
- RSS queue count, queue limits, offload set, SR-IOV mode;
- hugepage size/count per NUMA node, IRQ affinity, isolcpus/nohz_full;
- power/thermal state and sustained clock;
- benchmark IDs passed and any limits.

### 4.5 Minimum sizing study

The study must vary at least:

| Variable | Values |
|---|---|
| CPU cores per socket | 8, 16, 24, 28 |
| Memory | 64, 128, 192 GB; 4 vs 6 channels |
| NIC count/ports | 1 x 100G, 2 x 100G single-port, 1 x 2 x 100G, 2 x 25G |
| PCIe | Gen3 x16, Gen4 x16, x8 |
| Subscribers | 10K, 50K, 100K |
| Feature mix | L3, +ACL, +NAT, +CGNAT, +QoS, +logging |
| Combined | NAT + QoS + 100K subscribers + accounting |

Output: supported minimum, recommended, and maximum configurations, with the limiting resource stated
per row. No universal 16-core/64-GB/2x100G minimum is accepted.

### 4.6 Recommendation

1. Correct the reference CPU name/frequency and memory population.
2. Define exact BOMs and slot/NUMA maps for each supported configuration.
3. Validate E810 and ConnectX-6 variants with the exact firmware/driver/DPDK/VPP combination.
4. Publish a support matrix only after benchmark records exist.
5. Run the sizing study before any minimum hardware claim.

### 4.7 Risks

- A dual-port 100G NIC in one Gen3 x16 slot cannot support both ports at full bidirectional rate.
- A 128 GB 4-channel population has lower memory bandwidth than a 6-channel population.
- Unvalidated firmware/driver combinations can pass link-up but fail under load.

## 5. Event pipeline and logging (Q-02, Q-10, Q-23)

### 5.1 Option comparison

| Option | Durability | Backpressure | Recovery | CPU/RAM | Operations | Lock-in | Assessment |
|---|---|---|---|---|---|---|---|
| Native bounded queues | None across process crash | Drop-oldest with loss counter | Restart only | Lowest | Lowest | None | Necessary at the dataplane edge, insufficient alone |
| Local WAL/spool | Survives collector restart; disk-bound | Bounded disk; drop-oldest with alarm | Replay WAL | Moderate disk I/O | Moderate | None | Strong candidate for durability without a broker |
| Async persistence | Depends on sink | Bounded queue | Retry/replay | Moderate | Moderate | Low | Acceptable only with a durable buffer |
| Kafka-compatible broker | Replicated/durable per configuration | Producer backpressure isolated from dataplane | Replay/offset | Higher | Highest | Kafka API, low | Viable if operations can support it |
| Redpanda | Broker-dependent | Broker-dependent | Broker-dependent | Higher | High | Kafka API; license review | Candidate, not mandatory |
| External database direct | Durable but coupling | Dangerous if synchronous | DB recovery | High | High | High | Rejected for fast path; only via async sink |

No option may place a synchronous database or broker write in the packet-forwarding path.

### 5.2 Proposed architecture

```text
dataplane ring -> vrouter-log collector -> bounded local WAL/spool
                                             |-> broker abstraction (optional)
                                             |-> direct ClickHouse sink (optional)
                                             -> ClickHouse / archive
```

The collector must assign `event_id`, validate schema, and write a durable local record before
acknowledging upstream. The broker is a pluggable sink, not a mandatory product. If a broker is selected,
the collector uses only Kafka-compatible APIs. If no broker is selected, the WAL plus direct ClickHouse
sink must provide replay and loss accounting.

### 5.3 Comparison plan

Measure at 1K, 10K, 50K, and 100K events/s:

- enqueue latency p50/p99, collector CPU, RSS, disk write rate, fsync cost;
- end-to-end lag, loss, duplicate rate, recovery time after collector/broker/ClickHouse kill;
- disk-full, network-partition, and broker-unavailable behavior;
- operational steps to add/remove a broker;
- license and distribution terms.

### 5.4 Recommendation

1. Make the local WAL/spool mandatory for durability; keep the broker optional behind the abstraction.
2. Select the sink at G0 using measured comparison, not vendor claims.
3. Do not make Redpanda mandatory; review its license before distribution.
4. Keep per-flow logging optional and bounded until Q-02 is resolved.

### 5.5 ADR relationship

`ADR-0014` and `ADR-0015` already select a broker abstraction and require a G0 decision record. Making the
WAL mandatory is a refinement, not a contradiction. If approved, revise both ADRs to state the WAL
requirement and the broker-optional status explicitly.

## 6. HA state ownership and future synchronization (Q-05, Q-24)

### 6.1 State ownership matrix

| State | Owner | Persistence | v1 recovery | Future sync interface | RPO/RTO |
|---|---|---|---|---|---|
| Running/startup config | `vrouter-config` | PostgreSQL + commit log | Reload from DB | Versioned config replication | TBD |
| Subscriber sessions | `vrouter-subscriber` | 30 s checkpoint + RADIUS | Checkpoint, then RADIUS re-auth | Checkpoint/delta stream | TBD |
| IPv4/IPv6 leases | `vrouter-ipoe`/DHCP | PostgreSQL authoritative | Reload leases | Lease journal | TBD |
| NAT/PBA blocks | `vrouter-policy` | Checkpoint + allocation journal | Restore, verify no overlap | Allocation journal | TBD |
| QoS policy | `vrouter-policy` | Config-derived | Recompute from config | Config replication | TBD |
| Routing/RIB | `vrouter-routing` | Protocol state + peers | Recompute, BGP GR | No state sync; recompute | TBD |
| Logs/accounting | `vrouter-log` | WAL + ClickHouse | Replay/spool | At-least-once spool | TBD |
| Audit | `vrouter-api`/DB | Hash chain + PostgreSQL | Verify chain | Replicate anchors | TBD |
| Telemetry | `vrouter-telemetry` | Local TSDB | Restart | None | N/A |

RPO/RTO values are deliberately `TBD`; they require owner approval and benchmark evidence.

### 6.2 Failure domains

| Failure | v1 behavior | Limitation |
|---|---|---|
| Node loss | All sessions drop; subscribers re-authenticate | No HA |
| PSU failure | Redundant PSU if fitted | Site-dependent |
| NIC failure | Link down, BFD/reconvergence | No port-level redundancy unless bonded |
| Disk failure | RAID-1 for OS; spool/DB impact | Checkpoint/log loss possible |
| Kernel panic | Full node restart | Traffic outage |
| Dataplane crash | Restart and restore | Up to 60 s outage |
| Control-plane crash | Restart and reconcile | Session preservation best-effort |
| PostgreSQL failure | Config/lease writes degraded | Forwarding continues |
| Broker/ClickHouse failure | Log spool and loss counter | Compliance gap if spool overflows |

### 6.3 Future HA interfaces

Before any multi-node HA claim, define:

1. Versioned checkpoint/delta stream for subscriber and NAT state.
2. Config replication with commit ordering and conflict rules.
3. Lease and NAT allocation journal with no double allocation.
4. Fencing/lease API to prevent split-brain.
5. Health/role API and VIP movement (VRRP or anycast) with a stated choice.
6. RPO/RTO targets and failure tests for each state class.
7. Upgrade procedure for an HA pair.

### 6.4 Recommendation

1. Confirm single-node v1 and no HA claim.
2. The state ownership and persistence matrix is recorded in ADR-0026 (2026-12-05).
3. Require future sync interfaces to be versioned and out of the packet path.
4. Require a new ADR before any HA implementation.

### 6.5 Risks

- If state ownership is not separated now, future HA will require invasive redesign.
- Checkpoint I/O and recovery time at 100K sessions are unmeasured.

## 7. Upgrade, rollback and backup (Q-15, Q-16)

### 7.1 Upgrade mechanism

The A/B mechanism in `PROCESS_ARCHITECTURE.md` section 4.1 is technically plausible but unproven. The
10-minute rollback target remains provisional. A dataplane ABI change is a separate outage and must not
be hidden inside a control-plane upgrade.

Required evidence: drill record with pre-check, drain, checkpoint, switch, migration, start, verify,
rollback; sessions preserved/re-authenticated/lost; forwarding outage duration; named hardware.

### 7.2 Backup and restore

The backup baseline is technically sound: change-triggered plus daily full, encrypted, manifest,
monthly restore test, separate log retention. RPO/RTO per class are owner decisions, not engineering
defaults.

### 7.3 Recommendation

1. Keep 10 minutes provisional; do not make it an acceptance criterion until drill evidence exists.
2. Approve the backup technical baseline; leave RPO/RTO to SRE/Legal.
3. Publish a known limitation for dataplane ABI upgrades.

## 8. RADIUS interoperability (Q-18, Q-29)

### 8.1 Matrix

| Vendor | Product/version | Auth | Accounting | CoA | DM | Failover | IPv6 attributes | Result |
|---|---|---|---|---|---|---|---|---|
| FreeRADIUS | Current stable | Required | Required | Required | Required | Required | Required | Baseline |
| Commercial A | Target-market vendor | Required | Required | Required | Required | Required | Required | Record |
| Commercial B | Target-market vendor | Required | Required | Required | Required | Required | Required | Record |

Each row records product version, dictionary version, attribute set, vendor-specific behavior, and the
exact IPv6 attributes tested (`Framed-IPv6-Prefix`, `Delegated-IPv6-Prefix`, `NAS-IPv6-Address`,
accounting attributes).

### 8.2 Recommendation

1. Product/QA select two commercial vendors from the target market; do not claim support for unnamed
   vendors.
2. Execute the matrix before G3; attach it to the acceptance record.
3. Include IPv6-only, dual-stack, PD, CoA, DM, interim accounting, and failover cases.
4. Do not release on FreeRADIUS alone.

## 9. SNMP enterprise number (Q-09)

`99999` is an unregistered placeholder, not an assigned IANA Private Enterprise Number. It must not be
used in production. The Platform owner must obtain or verify an IANA PEN, replace the base OID, and
regenerate the MIBs. Until then, SNMP registration is a known limitation. No enterprise number is
invented in this document.

## 10. Summary of engineering recommendations

| Question | Recommendation | Gate | Evidence confidence |
|---|---|---|---|
| Q-06 | Adopt the measurement model; 200G is a target, not a result | G1 | High on method; no product evidence |
| Q-07 | Separate per-port and aggregate 64 B tests; hardware-dependent | G1 | High on arithmetic; no product evidence |
| Q-08 | Validate exact E810/ConnectX-6 SKUs, firmware, driver, DPDK | G0 | Medium; vendor/DPDK evidence only |
| Q-10 | Broker optional; WAL mandatory; choose sink at G0 | G0 | Medium; no comparison measurements |
| Q-14 | Run sizing study; no universal minimum | G0 | High on method; no study |
| Q-18 | FreeRADIUS + 2 commercial; execute matrix | G3 | High on method; no execution |
| Q-20 | Add IPv6 conformance/scale suite | G3 | High on gap; no execution |
| Q-21 | Adopt expanded benchmark matrix; pps arithmetic corrected | G1/G7 | High on model; no product evidence |
| Q-22 | Define exact R640 BOM and slot/NUMA map | G0 | High on platform constraints |
| Q-23 | Compare pipeline options; no sync writes | G0 | Medium; no comparison measurements |
| Q-24 | Approve state ownership; future sync interfaces | G0/post-GA | Medium; design proposal |
| Q-29 | Add IPv6 RADIUS attributes/accounting to matrix | G3 | High on gap; no execution |
| Q-30 | Publish validated firmware/driver/DPDK matrix | G7 | Medium; no validation |

## 10.1 ADR impact and proposed revisions

No ADR was modified during the original audit. The following potential revisions were identified for
owner approval; none was silently absorbed.

**2026-12-05 update.** ADR-0014 and ADR-0015 now carry partial-supersession notes to ADR-0025;
ADR-0026 records the single-node state matrix. The table below is the original audit proposal.

| ADR | Current decision | Conflict or refinement | Proposed action |
|---|---|---|---|
| ADR-0014 | Broker abstraction; Redpanda candidate | A mandatory local WAL would refine the pipeline | Done: partial-supersession note to ADR-0025 (2026-12-05) |
| ADR-0015 | PostgreSQL + ClickHouse + broker abstraction | WAL and direct-sink option need explicit status | Done: partial-supersession note to ADR-0025 (2026-12-05) |
| ADR-0021 | Single-node v1; future HA | State ownership/failure-domain matrix is incomplete | Done: ADR-0026 records the matrix and future interfaces (2026-12-05) |
| ADR-0022 | Native dual-stack core + transition subset | Transition features lack separate requirements/ADRs | Keep the decision; add feature-level requirements and, if needed, a transition ADR |
| ADR-0018 | Native SNMP agent | PEN is a placeholder | No decision conflict; obtain a PEN and regenerate MIBs |
| ADR-0020 | Selective offloads | Exact NIC/offload validation is incomplete | No decision conflict; publish the validated matrix |

## 11. External references

These are used for hardware interface facts and as upper-bound evidence. They are not vRouter results.

- Dell EMC PowerEdge R640 Technical Guide: PCIe Gen3 x16 slots, 6 memory channels, 24 DIMMs.
  <https://i.dell.com/sites/csdocuments/Shared-Content_data-Sheets_Documents/en/us/PowerEdge-R640-Technical-Guide.pdf>
- Intel Ethernet Network Adapter E810-CQDA2 product brief: PCIe 4.0 x16, PCIe 3.0 compatibility.
  <https://www.cisco.com/c/dam/en/us/products/collateral/servers-unified-computing/ucs-c-series-rack-servers/intel-e810-cqda2-ethernet-network-adapter-product-brief.pdf>
- NVIDIA ConnectX-6 Dx adapter card user manual: PCIe Gen 3.0/4.0 x16.
  <https://docs.nvidia.com/networking/display/ConnectX6DxENOCP3/Interfaces>
- DPDK 24.11 mlx5 documentation: ConnectX-6 Dx support.
  <https://doc.dpdk.org/guides-24.11/nics/mlx5.html>
- DPDK 24.11 NVIDIA NIC performance report: ConnectX-6 Dx 2 x 100G PCIe Gen4 zero-loss results.
  <https://fast.dpdk.org/doc/perf/DPDK_24_11_NVIDIA_NIC_performance_report.pdf>
- Intel NIC performance report with DPDK 21.11/25.03: E810-2CQDA2 2 x 100G zero-loss results.
  <https://fast.dpdk.org/doc/perf/DPDK_21_11_Intel_NIC_performance_report.pdf>
- Intel Xeon Platinum 8280 specifications: 28 cores, 2.7 GHz base, 6 channels, PCIe 3.0.
  <https://www.tomshardware.com/reviews/intel-cascade-lake-xeon-platinum-8280-8268-gold-6230-amd-epyc,6058.html>
- Dell Telecom Infrastructure Automation Suite compatibility matrix: E810/ConnectX-6 Dx validated
  firmware examples for R640-family deployments.
  <https://www.dell.com/en-us/infohub/articles/dell-telecom-infrastructure-automation-suite-2-5-release-compatibility-matrix>
- Dell community field report: E810-2CQDA2 bidirectional throughput below vendor claim on R650.
  <https://www.dell.com/community/en/conversations/systems-management-general/intel-ethernet-e810-2cqda2-nic-cant-reach-full-throughput/68b1df2da86bb633c69ff6f8>

## 12. Related documents

- `OPEN_QUESTIONS.md`, `COMPLETENESS_MATRIX.md`, `DOCUMENTATION_VALIDATION.md`
- `../05-performance/PERFORMANCE_REQUIREMENTS.md`, `../05-performance/BENCHMARK_PLAN.md`
- `../01-architecture/HARDWARE_ABSTRACTION.md`, `../01-architecture/PROCESS_ARCHITECTURE.md`
- `../02-subsystems/IPV6.md`, `../02-subsystems/RADIUS.md`, `../02-subsystems/DHCP.md`
- `../07-compliance/PTA_REQUIREMENTS.md`, `../07-compliance/CGNAT_LOGGING.md`
- `../10-decisions/ADR-0014.md`, `ADR-0015.md`, `ADR-0021.md`, `ADR-0022.md`


## 13. Compact appliance CPU topology clarification (2026-12-04)

The owner confirmed 28 physical cores arranged as 2 sockets x 14 physical cores per socket. This
resolves the topology portion of Q-31, but not the CPU SKU, RAM/DIMM population, SMT policy, BIOS
NUMA mode or NIC/PCIe mapping. The 56-core (2 x 28) reference remains a separate profile.

The compact target is 100K sessions at 40G ingress + 40G egress. The <=10% sustained and <=25% peak
CPU objectives remain feasibility targets. Recalculate packet-cycle budgets against the selected
CPU's sustained all-core frequency, actual NIC/PCIe path, wire accounting and feature set. Do not
use the illustrative 2.7 GHz estimate as a platform measurement.

The new POLICY_PRECEDENCE.md is a candidate policy-composition model; Q-39 requires owner review.
It does not change the accepted ACL-only firewall scope in ADR-0023 or authorize stateful firewall
implementation.
