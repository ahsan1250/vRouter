# NIC Qualification Matrix

> Document ID: VROUTER-AR-009 | Version: 0.1.0-draft | Status: Candidate matrix; no SKU certified
> Phase: 4 | Last updated: 2026-12-04

## 1. Purpose and qualification rule

This matrix converts the owner-confirmed NIC vendor/speed envelope into exact adapter candidates and
a repeatable qualification record. It is **not** a certification list. A vendor product page or DPDK
PMD support statement proves neither vRouter compatibility nor line-rate performance.

Supported vendors are Intel and NVIDIA (including Mellanox-branded ConnectX adapters). The supported
port-rate classes are 10G, 25G, 40G, 100G, 200G and 400G. The matrix is SKU-specific; family names
must never be used as a wildcard allow-list.

A SKU becomes `supported` only after all of the following are recorded and pass:

1. Exact manufacturer ordering code/SKU and PCI vendor/device/subsystem IDs.
2. Port count, exact port form factor, supported Ethernet link modes, FEC and optics/DAC/AOC.
3. Host platform, PCIe generation/width negotiated at runtime, root complex and NUMA locality.
4. Firmware/NVM/DDP package, kernel driver, RDMA stack where applicable, DPDK PMD and VPP release.
5. Binding mode, RX/TX queue limits, RSS types, MTU and required offload behavior.
6. Functional, failure, soak and performance test evidence for the exact combination.

## 2. Qualification state vocabulary

| State | Meaning | Dataplane attach policy |
|---|---|---|
| `supported` | Exact SKU + complete software/firmware/host tuple passed all mandatory tests | Allowed |
| `supported_with_limits` | Exact tuple passed with explicit, machine-enforced limitations | Allowed only within limits |
| `candidate` | Official product/PMD documentation identifies the family/SKU, but vRouter qualification is incomplete | Not allowed for production |
| `unvalidated` | Hardware is discovered but no exact trusted matrix row matches, or required evidence is missing | Not allowed for production |
| `unsupported` | Exact device or required combination is prohibited/incompatible | Refused |

Unknown PCI IDs are `unvalidated`, not silently accepted. A candidate is not promoted because its
family name resembles a supported adapter. The support matrix is versioned and its digest is included
in every hardware snapshot.

## 3. Exact candidate adapter records

The machine-readable candidate inventory is [nic-candidate-matrix.yaml](nic-candidate-matrix.yaml). It is a planning manifest, not a signed production allow-list. All rows below are **candidates**, not certified vRouter hardware. PCI IDs, firmware and full
software tuples must be captured from the actual adapter and matched against the exact vendor/DPDK
release documentation before promotion.

The matrix format is defined by [support-matrix-v1.schema.json](support-matrix-v1.schema.json).
Every signed matrix requires a monotonic `sequence` (`u64`) and an RFC 3339 `not_after` timestamp.
The loader rejects expired matrices, sequences older than the persisted last-accepted value and
duplicate complete PCI identity rows. The candidate YAML carries format values only; it is unsigned
and cannot admit a NIC.

### 3.1 Intel

| Exact adapter SKU | Port configuration / vendor speed statement | Target classes | PMD | PCIe / firmware notes | Current status |
|---|---|---|---|---|---|
| Intel Ethernet Converged Network Adapter X520-DA2 | Dual SFP+; 10GbE | 10G | `ixgbe` | Legacy generation; capture exact NVM and PCI IDs. Do not use as default new-build BOM without lifecycle review. | Candidate / legacy |
| Intel Ethernet Network Adapter X710-DA2 | Dual SFP+; 10/1GbE | 10G | `i40e` | PCIe 3.0 x8; capture exact NVM and PCI IDs; qualify separately from XXV710/XL710 variants. | Candidate |
| Intel Ethernet Network Adapter XXV710-DA2 | Dual SFP28; 25/10/1GbE | 10G, 25G | `i40e` | PCIe 3.0 x8; DPDK 26.11 i40e driver documentation lists XXV710 in the 700 Series controller family. | Candidate |
| Intel Ethernet Converged Network Adapter XL710-QDA2 | Dual QSFP+; 40GbE | 40G | `i40e` | PCIe 3.0 x8; verify exact cable/transceiver and 40G mode. | Candidate |
| Intel Ethernet Network Adapter E810-CQDA2 | Dual QSFP28; SKU-specific 100/50/25/10GbE modes | 10G, 25G, 100G (and 50G if separately qualified) | `ice` | Capture exact E810 NVM, kernel driver and DDP package. DPDK 26.11 ICE reference table lists E810 FW 5.10 and driver/DDP versions. | Candidate |
| Intel Ethernet Network Adapter E830-CQDA2 | Dual QSFP28; 200/100/50/25/10GbE | 10G, 25G, 100G, 200G (and 50G if separately qualified) | `ice` | PCIe 5.0 / PCIe 4.0 host interface options. DPDK 26.11 ICE reference table lists E830/E835 FW 2.20 and driver/DDP package versions. | Candidate |

**Intel release tuple reference — DPDK 26.11 ICE PMD:** kernel driver 2.7.6, default DDP 1.3.59,
Comms DDP 1.3.63, Wireless DDP 1.3.28, E810 FW 5.10 and E830/E835 FW 2.20. These are the
DPDK guide's reference values, not a universal firmware mandate. Use the exact tested-platform and
Intel release notes for the selected OS/kernel and product SKU. Record the DDP package variant and
SHA-256; E810 requires a valid DDP package for normal operation.

**Intel 700 Series reference — DPDK 26.11 i40e PMD:** the guide lists X710/XL710/XXV710 support and
reference kernel driver 2.30.83 / X710-family FW 9.58. This does not remove the requirement to
check the exact adapter NVM and supported media.

### 3.2 NVIDIA / Mellanox

| Exact adapter SKU / model | Port configuration / vendor speed statement | Target classes | PMD | PCIe / driver notes | Current status |
|---|---|---|---|---|---|
| NVIDIA ConnectX-8 C8180, ordering code 900-9X81E-00EX-ST0 | Single OSFP cage; vendor manual lists Ethernet 400/200/100Gb/s and lower Ethernet interfaces including 40/25/10GBASE modes | 10G, 25G, 40G, 100G, 200G, 400G, subject to exact media and link-mode validation | `mlx5` | PCIe Gen6 x16; Gen5 compatible. Use supported `mlx5_core`/RDMA stack; do not force-bind to `vfio-pci`. | Candidate |
| NVIDIA ConnectX-8 C8240, ordering code 900-9X81Q-00CN-ST0 | Dual QSFP112; vendor manual lists Ethernet 400/200/100Gb/s default modes | 100G, 200G, 400G; confirm per-port/aggregate mode and breakout with the exact vendor configuration | `mlx5` | PCIe Gen6 x16; Gen5 compatible. Confirm board power, cooling, airflow and host slot support. | Candidate |

The DPDK 26.11 MLX5 guide lists ConnectX-4 Lx through ConnectX-9 families and reports **total
bandwidth and maximum port count**, not a blanket per-port speed guarantee. Do not reinterpret its
family table as a port-mode table. The exact vendor SKU manual and supported-interface table govern
per-port modes. This matrix deliberately avoids claiming that every ConnectX family supports every
requested speed.

NVIDIA MLX5 uses a bifurcated driver model. The supported `mlx5_core` and RDMA kernel stack remain
loaded while DPDK `mlx5` accesses the device through the supported integration. Record the exact
kernel driver, rdma-core or MLNX_OFED release, firmware, DPDK PMD and VPP build.

## 4. Software compatibility tuple

No VPP/DPDK pair is approved by this document. The DPDK 26.11 documentation is a current PMD
capability reference as of this revision, **not** a selected product dependency. Select a VPP release
that officially supports the chosen DPDK version, build it reproducibly, then pin the pair.

Every matrix row must include:

| Field | Intel `ixgbe` / `i40e` / `ice` | NVIDIA `mlx5` |
|---|---|---|
| OS/kernel | Exact distro, kernel build and config | Exact distro, kernel build and config |
| Kernel driver | `ixgbe`, `i40e`, or `ice` version | `mlx5_core` and `mlx5_ib` versions |
| RDMA stack | N/A unless used by selected device | rdma-core or MLNX_OFED version |
| Firmware | Adapter-specific NVM/FW | Adapter-specific FW |
| Extra package | ICE DDP package type/version/hash when applicable | Required firmware bundle and package provenance |
| DPDK | Exact release, commit and build flags | Exact release, commit and build flags |
| VPP | Exact release, commit and DPDK integration mode | Exact release, commit and DPDK integration mode |
| Binding | Exact validated VFIO/UIO or kernel mode | `mlx5` bifurcated kernel/RDMA model |
| Host | BIOS, PCIe slot, negotiated width/speed, NUMA | BIOS, PCIe slot, negotiated width/speed, NUMA |

## 5. Mandatory qualification test matrix

Run each test on the exact SKU + firmware + driver + DPDK + VPP + host tuple. Repeat after any
change to a tuple member that can affect compatibility.

| Test ID | Test | Pass evidence |
|---|---|---|
| NIC-Q-001 | Identity | Manufacturer SKU, PCI IDs, subsystem IDs and physical port mapping match signed matrix row |
| NIC-Q-002 | PCIe | Negotiated generation/width recorded under load; no unexpected down-training or AER errors |
| NIC-Q-003 | Port/link modes | Each claimed speed negotiated with approved optics/DAC/AOC, FEC and peer |
| NIC-Q-004 | Driver/firmware | Exact kernel/RDMA driver, FW/NVM/DDP versions match approved tuple; no initialization warnings |
| NIC-Q-005 | DPDK PMD | EAL probes exact PCI BDF; PMD and device info match the matrix; no unsupported-device fallback |
| NIC-Q-006 | VPP integration | VPP owns the intended device and exposes expected interface, queues, link and offload state |
| NIC-Q-007 | RX/TX queues and RSS | Queue limits, RSS hash types and per-queue counters verified; no queue starvation |
| NIC-Q-008 | Offloads | Checksum, VLAN/QinQ, TSO and other enabled offloads pass positive and negative tests; disabled features stay disabled |
| NIC-Q-009 | Functional | IPv4/IPv6, VLAN, QinQ, MTU/jumbo, bidirectional forwarding and link flap |
| NIC-Q-010 | NUMA | Worker, queue and buffer locality verified; remote-memory use measured and bounded |
| NIC-Q-011 | Failure | Link loss/recovery, VPP restart, driver reset where supported, hotplug policy and PCIe AER behavior |
| NIC-Q-012 | Soak | 72-hour sustained load with no leak, uncorrected hardware error, unexplained reset or queue stall |
| NIC-Q-013 | Performance | 64/128/256/512/1024/1500-byte and IMIX; per-port/per-direction/aggregate throughput, PPS, loss, latency and CPU |
| NIC-Q-014 | Thermal/power | Adapter temperature, power and airflow remain within exact vendor limits under sustained load |

The throughput test must report line rate and aggregate separately. A two-port card's total bandwidth
must not be reported as per-port bandwidth. Test 400G only on an exact SKU and physical link mode
that explicitly supports it.

## 6. Qualification record format

One immutable evidence record is generated for each exact tuple:

```yaml
record_schema: vrouter.nic-qualification/v1
record_id: NICQ-<vendor>-<sku>-<host>-<tuple-hash>
status: candidate # candidate until every required test passes
vendor: Intel
product_name: Intel Ethernet Network Adapter E830-CQDA2
ordering_code: E830-CQDA2
pci:
  vendor_id: "8086"
  device_id: "<captured-from-device>"
  subsystem_vendor_id: "<captured-from-device>"
  subsystem_device_id: "<captured-from-device>"
  bdf: "<domain:bus:device.function>"
host:
  platform_sku: "<exact-server-sku>"
  bios: "<version>"
  pcie_max: {generation: 5, lanes: 16}
  pcie_negotiated: {generation: 5, lanes: 16}
  numa_node: 0
software:
  os_image: "<immutable-image-id>"
  kernel: "<exact-build>"
  kernel_driver: {name: ice, version: "<captured>"}
  firmware_nvm: "<captured>"
  ddp: {kind: comms, version: "<captured>", sha256: "<sha256>"}
  dpdk: {version: "<exact-version>", commit: "<sha>"}
  vpp: {version: "<exact-version>", commit: "<sha>"}
ports:
  - port_index: 0
    tested_speed_gbps: 200
    medium: "<vendor-approved-optic-or-cable>"
    fec: "<mode>"
    rx_queues: 0
    tx_queues: 0
tests:
  NIC-Q-001: {status: pending, evidence: null}
evidence:
  manifest_sha256: "<sha256>"
  test_run_id: "<immutable-run-id>"
  captured_at: "<RFC3339 UTC>"
  reviewer: "<role-or-identity>"
```

The example is a schema illustration only. Placeholder IDs, speeds, versions and NUMA values are not
evidence. The record must never be marked `supported` while any mandatory test is pending, waived
without authorization, or failed.

## 7. Compact 2 x 14-core platform constraints

The compact platform has 28 physical cores (2 sockets x 14), but no exact server/NIC BOM is approved.
Qualification must capture the actual PCIe slot topology and NUMA node for every port. A 200G or
400G adapter may be unusable at its maximum rate if the selected slot, riser, retimer, CPU root port,
memory bandwidth, cooling or power budget is insufficient.

Do not assume a PCIe x16 slot is electrically x16 or that a slot is attached to the expected CPU.
Read the negotiated PCIe link at runtime and compare it with the motherboard/server service manual.
The exact compact profile remains blocked on Q-22 and Q-38.

## 8. Authoritative references

- [DPDK 26.11 ICE PMD](https://doc.dpdk.org/guides-26.11/nics/ice.html) — supported Intel 800-series controllers and release-specific driver/FW/DDP table.
- [DPDK 26.11 I40E PMD](https://doc.dpdk.org/guides-26.11/nics/i40e.html) — X710/XL710/XXV710 and 10/25/40G family support.
- [DPDK 26.11 IXGBE PMD](https://doc.dpdk.org/guides-26.11/nics/ixgbe.html) — X520 and other 10G adapter support.
- [DPDK 26.11 MLX5 PMD](https://doc.dpdk.org/guides-26.11/nics/mlx5.html) — ConnectX family support and total-bandwidth/port-count reference.
- [Intel E830 adapter portfolio](https://www.intel.com/content/www/us/en/ark/products/series/241360/intel-ethernet-e830-network-adapters-up-to-200gbe.html) — exact E830-CQDA2 and other E830 product variants.
- [Intel XXV710-DA2 specifications](https://www.intel.com/content/www/us/en/products/sku/95260/intel-ethernet-network-adapter-xxv710da2/specifications.html).
- [Intel Ethernet PCIe product guide](https://cdrdv2-public.intel.com/252454/Intel%20Ethernet%20Network%20Adapters_PCIe_Product_Guide_029.pdf).
- [NVIDIA ConnectX-8 SuperNIC specifications](https://networking-docs.nvidia.com/connectx8hw/specifications) — C8180/C8240 interface, PCIe and Ethernet modes.

## 9. Related documents

- [Hardware Abstraction](HARDWARE_ABSTRACTION.md)
- [Hardware Probe Implementation Specification](HWPROBE_IMPLEMENTATION_SPEC.md)
- [NUMA Design](../04-dataplane/NUMA_DESIGN.md)
- [Acceptance Gates](../11-implementation/ACCEPTANCE_GATES.md)
- [Open Questions](../12-validation/OPEN_QUESTIONS.md)
