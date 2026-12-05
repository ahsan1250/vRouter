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
  "schema_version": "vrouter.hwcaps/v1",
  "probe_version": "not-yet-implemented",
  "generated_at": "2026-12-04T00:00:00Z",
  "inventory_generation": 0,
  "support_matrix": {"id": "vrouter-nic-matrix", "version": "0.1.0-draft", "sha256": "0000000000000000000000000000000000000000000000000000000000000000", "signature_key_id": "not-configured", "signature_valid": false},
  "platform": {"vendor": "Dell", "model": "PowerEdge R640", "bios": "x.y.z"},
  "cpu": {"arch": "x86_64", "model": "Xeon Platinum 8280", "socket_count": 2, "physical_cores": 56, "physical_cores_per_socket": 28, "logical_cpus": 56, "threads": 56, "threads_per_core": 1,
          "numa_nodes": [{"node_id": 0, "cpu_ids": [], "memory_bytes": 68719476736}, {"node_id": 1, "cpu_ids": [], "memory_bytes": 68719476736}], "base_mhz": 2700, "flags": ["avx2", "avx512f"],
          "sockets": [{"socket_id": 0, "model": "Xeon Platinum 8280", "physical_cores": 28, "logical_cpus": 28, "numa_nodes": [0]}, {"socket_id": 1, "model": "Xeon Platinum 8280", "physical_cores": 28, "logical_cpus": 28, "numa_nodes": [1]}]},
  "memory": {"total_gb": 128, "dimm_count": 8, "channels_per_socket": 4, "dimm_population": "8 x 16 GB", "ecc": true},
  "hugepages": {"size_1g": 8, "size_2m": 0},
  "nics": ["Intel E810-CQDA2 (0000:3b:00.0)"],
  "nic_capabilities": [{"pci_bdf": "0000:3b:00.0", "pci_device_id": "0000",
            "vendor": "Intel", "model": "Intel E810-CQDA2", "port_count": 2,
            "supported_port_speeds_gbps": [10, 25, 50, 100],
            "negotiated_port_speeds_gbps": [100],
            "kernel_driver": "ice", "driver_version": "qualified-version",
            "dpdk_pmd": "ice", "dpdk_version": "qualified-version", "vpp_version": "qualified-version",
            "binding_mode": "vfio-pci", "firmware_version": "qualified-NVM-DDP",
            "pcie_generation": 4, "pcie_lanes": 16, "numa_node": 0,
            "rx_queues": 64, "tx_queues": 64,
            "offloads": ["rx_checksum", "tx_checksum", "tso", "vlan_strip", "vlan_insert"],
            "support_status": "unvalidated",
            "product_sku": "E810-CQDA2", "pci_vendor_id": "8086",
            "pci_subsystem_vendor_id": "0000", "pci_subsystem_device_id": "0000",
            "pcie_max_generation": 4, "pcie_max_lanes": 16,
            "pcie_negotiated_generation": 4, "pcie_negotiated_lanes": 16,
            "ports": [
              {"port_index": 0, "vpp_interface": "Ethernet0/0/0", "link_up": false,
               "current_speed_gbps": 0, "supported_speeds_gbps": [10, 25, 50, 100],
               "rx_queues": 0, "tx_queues": 0, "support_status": "unvalidated"},
              {"port_index": 1, "vpp_interface": "Ethernet0/0/1", "link_up": false,
               "current_speed_gbps": 0, "supported_speeds_gbps": [10, 25, 50, 100],
               "rx_queues": 0, "tx_queues": 0, "support_status": "unvalidated"}]}],
  "storage": [{"device": "/dev/nvme0n1", "model": "Dell Express Flash", "size_gb": 1920}],
  "support_status": "unvalidated",
  "support_reasons": ["Synthetic example; PCI IDs and versions are placeholders."],
  "discovery_errors": []
}
```

The example is illustrative only; placeholder identity, queue, time and support-matrix values are not a discovered snapshot and must not be used as qualification evidence. The canonical file schema is `hwcaps-v1.schema.json`; the synthetic fixture is `hwcaps-v1.example.json`. It shows 128 GB in 8 x 16 GB (4 channels per socket). A 6-channel population requires 12 DIMMs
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
Phase A also provides optional read-only `ethtool -i` and `devlink dev info` argument-array collectors
for supplemental driver/firmware identity; their output is not capability or support truth.
Do not parse human-readable `lspci` output as the production source of truth.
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

## 6. NIC support envelope and exact-SKU qualification

vRouter targets standard PCIe Intel and NVIDIA/Mellanox Ethernet adapters using DPDK PMDs. The
owner-confirmed speed classes are 10G, 25G, 40G, 100G, 200G and 400G. They are port-rate classes,
not a promise that every adapter or family supports every rate.

The exact candidate SKUs, PMDs, release references, per-port modes and qualification states are
maintained in [NIC Qualification Matrix](NIC_QUALIFICATION_MATRIX.md). Current examples include
Intel X520-DA2, XXV710-DA2, XL710-QDA2, E810-CQDA2 and E830-CQDA2, and NVIDIA ConnectX-8 C8180
(900-9X81E-00EX-ST0) and C8240 (900-9X81Q-00CN-ST0). Every listed row is still a candidate until
its exact PCI IDs, firmware, driver, DPDK/VPP tuple, host PCIe/NUMA layout, media and test evidence
are captured and approved.

DPDK 26.11 documentation is used as a current PMD capability reference for ICE, I40E, IXGBE and
MLX5. It is not yet the selected vRouter DPDK dependency. The product must pin a VPP release and
a compatible DPDK release as one tested tuple. Do not assume a current DPDK PMD can be linked to
any arbitrary VPP build.

Important distinctions:

- DPDK family support does not certify every adapter SKU.
- Adapter aggregate bandwidth is not the same as per-port bandwidth.
- Advertised speed modes are not the currently negotiated link speed.
- PCIe maximum capability is not the negotiated PCIe generation/width.
- A device is `supported` only after exact-SKU hardware qualification passes.
- A device outside the matrix or with incomplete identity remains `unvalidated`; no implicit PMD
  fallback or automatic driver rebinding is allowed.

## 6.1 Required qualification record

Every adapter/port record captures exact product/SKU, PCI vendor/device/subsystem IDs, BDF,
port mapping, supported and negotiated Ethernet modes, media/FEC, PCIe maximum and negotiated
generation/width, root complex, NUMA node, kernel/RDMA driver, firmware/NVM/DDP, DPDK PMD/version,
VPP version, binding model, RX/TX queue limits and configured counts, RSS types, offloads,
MTU limits, thermal/power state and benchmark evidence.

See [NIC Qualification Matrix](NIC_QUALIFICATION_MATRIX.md) for the exact candidate inventory,
mandatory NIC-Q-001..014 test set and evidence record format.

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
| Unsupported or unknown NIC model/PCI ID | Port left unbound, alarm, `VR-HW-1103` |
| Hardware inventory incomplete or ambiguous | Refuse affected device, `VR-HW-1105` / `VR-HW-1107` |
| Support matrix digest invalid | Reject matrix, `VR-HW-1106` |
| DPDK/VPP runtime capability unavailable | Refuse production attach, `VR-HW-1108` |
| Stale hardware snapshot | Alarm and enforce age policy, `VR-HW-1109` |
| PCIe link below qualified minimum | Apply exact row policy, `VR-HW-1202` |
| NIC NUMA locality unknown | No locality claim, `VR-HW-1203` |
| Insufficient hugepages | `vrouter-dp` refuses to start, `VR-HW-1102` |
| IOMMU disabled | Boot refused unless `iommu=pt` validated, `VR-HW-1104` |
| Mixed NUMA port placement | Warning; cross-node penalty documented, `VR-HW-1201` |
| Firmware below baseline | Warning or refusal per matrix policy |

## 10. Hardware qualification tests

The complete adapter qualification suite is NIC-Q-001..014 in
[NIC Qualification Matrix](NIC_QUALIFICATION_MATRIX.md). It covers exact PCI/SKU identity, PCIe
negotiation, link modes/media/FEC, driver/firmware/DDP, DPDK PMD, VPP integration, queues/RSS,
offloads, functional forwarding, NUMA, failure recovery, 72-hour soak, performance and thermal/power.

In addition, the platform acceptance suite verifies CPU/socket/core/SMT topology, CPU isolation,
NUMA-local hugepages, memory population, IOMMU, PCIe AER recovery and 72-hour memory-leak behavior.
Intel and NVIDIA/Mellanox are qualified independently; one vendor's pass never qualifies the other.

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



## 12. Related documents

- `../05-performance/CPU_BUDGET.md`
- `../05-performance/MEMORY_BUDGET.md`
- `../04-dataplane/NUMA_DESIGN.md`
- `../10-decisions/ADR-0013.md`, `ADR-0020.md`
- `NIC_QUALIFICATION_MATRIX.md`
- `HWPROBE_IMPLEMENTATION_SPEC.md`


