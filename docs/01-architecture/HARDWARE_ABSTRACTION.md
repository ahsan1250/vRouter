# Hardware Abstraction

> Document ID: VROUTER-AR-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-04

## 1. Purpose

The software must not depend on one NIC model, one CPU SKU, or one PCIe layout. A hardware capability
model is discovered at boot, validated against a support matrix, and published to the control plane.
Unsupported combinations fail closed with a clear error rather than degrading silently.

## 2. Hardware capability model

`hwcaps` is a versioned JSON document produced by `vrouter-hwprobe` and consumed by `vrouter-dp` and
`vrouter-config`:

```json
{
  "schema_version": "1.0",
  "platform": {"vendor": "Dell", "model": "PowerEdge R640", "bios": "x.y.z"},
  "cpu": {"arch": "x86_64", "model": "Xeon Platinum 8280", "sockets": 2, "physical_cores": 56, "physical_cores_per_socket": 28, "threads": 56,
          "numa_nodes": 2, "base_mhz": 2700, "flags": ["avx2", "avx512f"]},
  "memory": {"total_gb": 128, "channels_per_socket": 4, "dimm_population": "8 x 16 GB", "ecc": true},
  "hugepages": {"size_1g": 8, "size_2m": 0},
  "nics": [{"pci_bdf": "0000:3b:00.0", "pci_device_id": "vendor-specific-id",
            "vendor": "Intel", "model": "Intel E810-CQDA2", "port_count": 2,
            "supported_port_speeds_gbps": [10, 25, 50, 100],
            "negotiated_port_speeds_gbps": [100, 100],
            "kernel_driver": "ice", "driver_version": "qualified-version",
            "dpdk_pmd": "ice", "dpdk_version": "qualified-version", "vpp_version": "qualified-version",
            "binding_mode": "vfio-pci", "firmware_version": "qualified-NVM-DDP",
            "pcie_generation": 4, "pcie_lanes": 16, "numa_node": 0,
            "rx_queues": 64, "tx_queues": 64,
            "offloads": ["rx_checksum", "tx_checksum", "tso", "vlan_strip", "vlan_insert"],
            "support_status": "unvalidated"}],
  "storage": [{"device": "/dev/nvme0n1", "model": "Dell Express Flash", "size_gb": 1920}],
  "support_status": "unvalidated"
}
```

The example shows 128 GB in 8 x 16 GB (4 channels per socket). A 6-channel population requires 12 DIMMs
and a different capacity, for example 192 GB in 12 x 16 GB. The exact population is part of the support
matrix and must not be inferred from the total capacity.

## 3. Discovery sequence

The discovery process is split into a pre-VPP Linux inventory and a post-start VPP/DPDK runtime
inventory. The Rust probe must not independently initialize DPDK against a NIC already owned by VPP.

```mermaid
sequenceDiagram
  participant B as Boot
  participant H as Rust vrouter-hwprobe
  participant L as Linux sysfs/netlink
  participant V as VPP vrouter-hwcap C plugin
  participant M as Signed support matrix
  participant D as Rust control plane
  B->>H: Start read-only host inventory
  H->>L: PCI, CPU, NUMA, driver, firmware and netdev facts
  H->>M: Exact PCI/SKU/software tuple match
  B->>V: Start VPP and DPDK
  H->>V: Versioned VPP binary API capability request
  V->>V: Read DPDK ethdev info/link/queue/offload capabilities
  V-->>H: Per-device and per-port runtime facts
  H->>H: Join by PCI BDF and physical port identity
  H->>M: Re-evaluate exact support tuple
  H->>H: Atomic hwcaps snapshot
  H-->>D: Supported / limited / candidate / unvalidated / unsupported
  D->>D: Enforce attach policy before enabling interfaces
```

Linux discovery uses structured sysfs, rtnetlink, ethtool generic netlink, devlink and CPUID sources.
Do not parse human-readable `lspci` or `ethtool` output as the production source of truth.
DPDK-owned device capabilities are queried inside VPP through the read-only `vrouter-hwcap` plugin.
See [HWPROBE Implementation Specification](HWPROBE_IMPLEMENTATION_SPEC.md).
## 4. CPU and NUMA allocation

| Class | Allocation | Notes |
|---|---|---|
| OS and housekeeping | 2 physical cores, NUMA node 0 | Interrupts, systemd, logging |
| Control plane | 4-8 physical cores, both nodes | Rust services, sharded by service |
| Dataplane workers | Remaining physical cores, 1:1 with RX/TX queues | SMT disabled, isolated |
| Management/web | Shares control-plane cores via cgroups | CPU quota, not isolation |
| Database | 2-4 cores, local NVMe | Can be external in future |

Rules:

- Workers never share a physical core with control-plane or OS tasks.
- Worker-to-NIC assignment respects NUMA node of the PCIe device.
- Memory for a worker's mempool is allocated on its NUMA node.
- `isolcpus`, `nohz_full`, and `rcu_nocbs` isolate worker cores.
- IRQ affinity excludes worker cores; MSI-X vectors are bound to housekeeping cores.

## 5. Hugepages and memory

- 1 GB hugepages are the default for VPP buffers and session tables.
- 2 MB hugepages are permitted for small deployments.
- Hugepage count is computed from port count, queue count, buffer count, and table sizes; the formula
  is in `../05-performance/MEMORY_BUDGET.md`.
- If fewer hugepages are available than required, `vrouter-dp` fails to start with `VR-HW-1102`.
- Hugepages are reserved at boot via kernel command line and never overcommitted.

## 6. NIC support envelope and qualification matrix

vRouter is designed for **standard PCIe Ethernet adapters** from Intel and NVIDIA/Mellanox using
upstream DPDK poll-mode drivers (PMDs). No proprietary SmartNIC/DPU datapath offload is required for
the baseline forwarding architecture. The following port-rate classes are in scope:

| Port-rate class | Intel candidate families | NVIDIA/Mellanox candidate families | DPDK PMD |
|---:|---|---|---|
| 10 GbE | X520, X710, E810/E830 variants | ConnectX-4 Lx, ConnectX-5/6/7/8 variants | `ixgbe`, `i40e`, `ice`, `mlx5` as applicable |
| 25 GbE | XXV710, E810, E830 variants | ConnectX-4 Lx, ConnectX-5/6/7/8 variants | `i40e`, `ice`, `mlx5` |
| 40 GbE | XL710 variants | ConnectX-4/5/6 and later variants that expose 40G mode | `i40e`, `mlx5` |
| 100 GbE | E810 variants | ConnectX-4/5/6/7/8 variants | `ice`, `mlx5` |
| 200 GbE | E830 variants | ConnectX-7/8 variants | `ice`, `mlx5` |
| 400 GbE | No Intel adapter family is committed in this baseline | ConnectX-7/8 400G-capable variants | `mlx5` |

This is a **vendor and speed-class support envelope**, not a declaration that every model, port,
optic, breakout mode or firmware combination is certified. Port rates are SKU-dependent. A single
adapter may expose lower rates, multiple ports, or a different aggregate bandwidth than another
variant in the same family. 400GbE is currently a NVIDIA/Mellanox candidate class; Intel 200GbE
adapters are candidates through E830. Exact SKU qualification remains mandatory.

### 6.1 Candidate family examples (not yet certified)

| Vendor/family | Example model families | Relevant PMD | Candidate rate envelope | Qualification state |
|---|---|---|---|---|
| Intel 10G/25G/40G | X520, X710, XXV710, XL710 | `ixgbe`, `i40e` | 10/25/40G by exact SKU | Candidate; not certified |
| Intel 100G | E810 | `ice` | 10/25/50/100G by exact SKU | Candidate; not certified |
| Intel 200G | E830 | `ice` | 10/25/50/100/200G by exact SKU | Candidate; not certified |
| NVIDIA/Mellanox 10G-100G | ConnectX-4 Lx, ConnectX-4, ConnectX-5, ConnectX-6/6 Dx | `mlx5` | 10/25/40/50/100G by exact SKU | Candidate; not certified |
| NVIDIA/Mellanox 200G | ConnectX-7/8 variants | `mlx5` | Up to 200G by exact SKU | Candidate; not certified |
| NVIDIA/Mellanox 400G | ConnectX-7/8 400G variants | `mlx5` | Up to 400G by exact SKU | Candidate; not certified |

DPDK PMD family support does not certify vRouter behavior or every adapter SKU. The release-pinned
DPDK documentation and vendor compatibility matrix must both list the exact device. For example,
Intel's `ice` PMD covers E810/E830 10-200G controller families, while NVIDIA's `mlx5` PMD covers
ConnectX families including 400G-capable adapters. The precise model, PCI device ID, firmware,
kernel/RDMA driver, DPDK version, VPP version, queue/RSS limits, optics and offload set must be
recorded for each qualified combination.

The performance reference profile currently names DPDK 24.11; that older pin is not evidence that it supports the E830 or ConnectX-7/8 candidates described here. In particular, the DPDK 25.11 ICE/MLX5 documentation is the current reference for the 200G/400G candidate families. Select a VPP/DPDK-compatible release pair and pin it per support-matrix row before qualification.

A row becomes **supported** only after section 10 qualification passes and its evidence is attached.
Until then it remains `candidate` or `unvalidated`. A NIC outside the two vendor families is
unsupported by the default product matrix unless Platform explicitly approves and audits an
experimental override.

### 6.2 Required support-record fields

Every qualified adapter/port combination records: vendor, exact product/SKU and PCI device ID,
port count and supported link modes, PCIe generation/width negotiated at runtime, firmware/NVM/DDP
version, kernel driver and version, DPDK PMD and version, VPP version, driver binding mode, NUMA node
and PCIe root complex, RSS hash and queue limits, RX/TX queue counts, offloads, optics/DAC/AOC,
SR-IOV mode if used, thermal/power state and benchmark evidence.

### 6.3 Vendor and DPDK references

The family/rate envelope is based on vendor and upstream PMD capability documentation, not on a
vRouter benchmark or certification:

- Intel E830 adapter portfolio (up to 200GbE): https://www.intel.com/content/www/us/en/ark/products/series/241360/intel-ethernet-e830-network-adapters-up-to-200gbe.html
- DPDK Intel ICE PMD supported controller families and 10/25/50/100/200G scope: https://doc.dpdk.org/guides-25.11/nics/ice.html
- DPDK Intel PMD-to-family index: https://core.dpdk.org/supported/nics/intel/
- DPDK NVIDIA/Mellanox MLX5 PMD and ConnectX family support: https://doc.dpdk.org/guides-25.11/nics/mlx5.html

These upstream/vendor references establish that a PMD or family is available; they do not replace
vRouter's own exact-SKU, firmware, PCIe, NUMA and workload qualification.

## 7. PCIe and queue design

- Driver binding is PMD-specific; do not force every adapter onto `vfio-pci`.
- Intel `ixgbe`/`i40e`/`ice` PMD deployments normally use the validated VFIO/UIO binding
  mode selected by the release profile; VFIO with IOMMU is the preferred isolated baseline.
- NVIDIA/Mellanox `mlx5` uses its bifurcated PMD model: the supported `mlx5_core`/`mlx5_ib`
  kernel/RDMA stack remains loaded and the DPDK PMD accesses the device through that supported
  integration. Do not unbind an `mlx5` device to `vfio-pci` unless a separately validated
  device/DPDK mode explicitly requires it.
- The discovered binding mode, kernel modules and PMD must match the exact support-matrix row.
- Each port exposes N RX and N TX queues, where N is chosen from core count and NUMA topology.
- Queue count is a power of two where the NIC requires it; the effective count is recorded in hwcaps.
- RSS hash covers IPv4/IPv6 5-tuple, PPPoE session ID where supported, and VLAN.
- Flow director/ntuple is used only for control-plane steering, not subscriber flows.
- SR-IOV is supported for L2 wholesale handoff; VF queues are mapped to dedicated workers.

## 8. Offload policy

| Offload | Use | Constraint |
|---|---|---|
| RX checksum | Yes | Must not hide malformed packets from ACL/NAT |
| TX checksum | Yes | Required for 100G performance |
| TSO/GSO | Yes on egress | Must preserve per-subscriber shaping semantics |
| VLAN strip/insert | Yes | Metadata must retain original tag for QinQ |
| RSS | Yes | Hash must be stable across reboots for flow affinity |
| Flow director | Control plane only | Not used to pin subscriber flows |
| SR-IOV | L2 wholesale | No per-subscriber QoS across VF boundary |
| MACsec | Optional | Requires NIC and license support |
| Timestamping | Telemetry only | Not in fast path |

Any offload that would bypass NAT, ACL, or QoS accounting is disabled.

## 8.1 Minimum sizing study (required)

The reference R640 configuration in `../05-performance/PERFORMANCE_REQUIREMENTS.md` is a measurement
baseline, not a minimum. Minimum sizing must be derived from a study that varies:

| Variable | Range to study |
|---|---|
| CPU cores per socket | 8, 16, 24, 28 |
| SMT | Off for workers; on for control plane |
| Memory | 32, 64, 128 GB |
| NIC count and speed | 1/2/4 ports across 10G, 25G, 40G, 100G, 200G and 400G classes; include mixed-rate and breakout configurations |
| PCIe generation/lanes | Gen3 x16, Gen4 x16, bifurcation |
| Subscriber scale | 10K, 50K, 100K |
| Feature mix | Routing only; +NAT; +HQoS; +logging |
| HA/upgrade reserve | Headroom for control-plane restart and A/B slots |

The study must produce a table of supported minimum, recommended, and maximum configurations, with the
NIC PCIe requirement stated per row. Until the study is complete, no minimum is asserted.

## 9. Unsupported hardware behavior

| Condition | Result |
|---|---|
| Unsupported CPU architecture | Boot refused, `VR-HW-1101` |
| Unsupported NIC model | Port left unbound, alarm, `VR-HW-1103` |
| Insufficient hugepages | `vrouter-dp` refuses to start, `VR-HW-1102` |
| IOMMU disabled | Boot refused unless `iommu=pt` validated, `VR-HW-1104` |
| Mixed NUMA port placement | Warning; cross-node penalty documented, `VR-HW-1201` |
| Firmware below baseline | Warning or refusal per matrix policy |

## 10. Hardware qualification tests

- CPU topology and isolation verification.
- Qualify Intel and NVIDIA/Mellanox adapter families independently; a pass on one vendor does not
  qualify the other.
- Verify each supported port-rate class (10/25/40/100/200/400GbE) using exact SKUs and optics;
  unsupported link modes must be reported, never inferred from family branding.
- Confirm PMD-specific binding (Intel VFIO/UIO profile versus NVIDIA/Mellanox mlx5 bifurcated
  kernel/RDMA driver model), IOMMU requirements and safe restart/rebind behavior.
- NUMA locality test: all worker buffers and queues on the local node.
- Hugepage allocation and leak test over 72 hours.
- NIC firmware/driver matrix test per model.
- Offload correctness: checksum, TSO, VLAN, RSS distribution.
- PCIe error injection (AER) and recovery.
- Thermal/power soak at sustained 70% load.

## 11. Related documents

- `../05-performance/CPU_BUDGET.md`
- `../05-performance/MEMORY_BUDGET.md`
- `../04-dataplane/NUMA_DESIGN.md`
- `../10-decisions/ADR-0013.md`, `ADR-0020.md`


## 11. Compact appliance profile: confirmed 2 x 14 physical cores

The owner-confirmed compact profile has two CPU sockets with 14 physical cores per socket, 28
physical cores total. This is a CPU-topology fact, not a complete platform BOM. Exact CPU SKU,
stepping, microcode, frequency behavior, SMT policy, memory/DIMM population, BIOS NUMA/SNC mode,
NIC model/port count, PCIe generation/width and NIC-to-socket locality remain unresolved.

The hardware probe must report physical cores separately from logical CPUs and SMT siblings. It
must not assume that Linux CPU IDs 0-13 belong to socket 0 and 14-27 to socket 1; discover topology
through OS/sysfs and cross-check with firmware/CPUID. It must discover NUMA node IDs independently
from socket IDs and map each NIC port/queue to its PCIe root and NUMA node.

The existing JSON capability example in section 2 describes a separate reference-like machine and
must not be reused as the compact appliance BOM. For the compact profile, the generated capability
record must show sockets=2, physical_cores_per_socket=14, physical_cores=28, plus actual logical
CPU count, NUMA node map, memory topology and NIC PCI locality. Support status remains unvalidated
until the complete CPU + memory + NIC + firmware + kernel/driver/DPDK/VPP combination passes the
support matrix and benchmark gates.

The 2 housekeeping + 3 control/service + up to 23 dataplane allocation is only a candidate
experiment. Final affinity must be calculated from actual NIC queue locality and memory bandwidth.
Do not reserve a fixed number of dataplane workers before measuring per-socket RX/TX queues and
remote-memory cost.
