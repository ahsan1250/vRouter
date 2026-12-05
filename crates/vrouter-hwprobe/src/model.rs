//! Hardware capability snapshot model aligned with `hwcaps-v1.schema.json`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Snapshot schema version.
pub const HWCAPS_SCHEMA_VERSION: &str = "vrouter.hwcaps/v1";

/// Support decision for an adapter or port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SupportStatus {
    /// Exact signed record and all constraints satisfied.
    Supported,
    /// Exact signed record with explicit limits.
    SupportedWithLimits,
    /// Exact candidate record without complete qualification evidence.
    Candidate,
    /// Hardware present but identity or matrix match incomplete.
    Unvalidated,
    /// Explicit deny or incompatible tuple.
    Unsupported,
}

impl SupportStatus {
    /// Returns true only for states that may be admitted to the dataplane.
    #[must_use]
    pub const fn is_admissible(self) -> bool {
        matches!(self, Self::Supported | Self::SupportedWithLimits)
    }

    fn rank(self) -> u8 {
        match self {
            Self::Supported => 0,
            Self::SupportedWithLimits => 1,
            Self::Candidate => 2,
            Self::Unvalidated => 3,
            Self::Unsupported => 4,
        }
    }

    /// Returns the least favourable status.
    #[must_use]
    pub fn worst(self, other: Self) -> Self {
        if other.rank() > self.rank() {
            other
        } else {
            self
        }
    }
}

/// NIC vendor accepted by the schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NicVendor {
    /// Intel Ethernet adapter.
    Intel,
    /// NVIDIA/Mellanox adapter.
    NVIDIA,
}

/// DPDK poll-mode driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DpdkPmd {
    /// ixgbe.
    Ixgbe,
    /// i40e.
    I40e,
    /// ice.
    Ice,
    /// mlx5.
    Mlx5,
}

/// Driver binding model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BindingMode {
    /// VFIO PCI binding.
    #[serde(rename = "vfio-pci")]
    VfioPci,
    /// UIO binding.
    #[serde(rename = "uio")]
    Uio,
    /// MLX5 bifurcated kernel/RDMA model.
    #[serde(rename = "mlx5-bifurcated")]
    Mlx5Bifurcated,
    /// Kernel netdev binding.
    #[serde(rename = "kernel-netdev")]
    KernelNetdev,
    /// Unknown binding.
    #[serde(rename = "unknown")]
    Unknown,
}

/// PCI function role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FunctionType {
    /// Physical function.
    PhysicalFunction,
    /// Virtual function.
    VirtualFunction,
    /// Subfunction.
    Subfunction,
    /// Representor.
    Representor,
    /// Unknown.
    Unknown,
}

/// Signed support-matrix provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportMatrix {
    /// Matrix identifier.
    pub id: String,
    /// Matrix version.
    pub version: String,
    /// SHA-256 of the signed matrix bytes.
    pub sha256: String,
    /// Trusted key identifier.
    pub signature_key_id: String,
    /// Signature verification result.
    pub signature_valid: bool,
}

/// Host platform identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformIdentity {
    /// System vendor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    /// Product name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_name: Option<String>,
    /// Model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Product SKU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_sku: Option<String>,
    /// BIOS version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bios_version: Option<String>,
    /// Board name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_name: Option<String>,
    /// Chassis name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chassis_name: Option<String>,
}

/// CPU socket.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CpuSocket {
    /// Socket identifier.
    pub socket_id: u32,
    /// Model string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Microcode revision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub microcode: Option<String>,
    /// Physical cores.
    pub physical_cores: u32,
    /// Logical CPUs.
    pub logical_cpus: u32,
    /// NUMA nodes attached to this socket.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub numa_nodes: Vec<u32>,
    /// Core identifiers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub core_ids: Vec<u32>,
}

/// NUMA node capability.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumaNodeCapability {
    /// Node identifier.
    pub node_id: u32,
    /// CPU identifiers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cpu_ids: Vec<u32>,
    /// Memory bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
    /// 1 GiB hugepages total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hugepages_1g_total: Option<u64>,
    /// 1 GiB hugepages free.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hugepages_1g_free: Option<u64>,
    /// 2 MiB hugepages total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hugepages_2m_total: Option<u64>,
    /// 2 MiB hugepages free.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hugepages_2m_free: Option<u64>,
}

/// CPU topology.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CpuTopology {
    /// Architecture.
    pub architecture: String,
    /// Architecture alias.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arch: Option<String>,
    /// Model string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Microcode revision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub microcode: Option<String>,
    /// Socket count.
    pub socket_count: u32,
    /// Sockets.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sockets: Vec<CpuSocket>,
    /// Physical core count.
    pub physical_cores: u32,
    /// Physical cores per socket.
    pub physical_cores_per_socket: u32,
    /// Logical CPU count.
    pub logical_cpus: u32,
    /// Thread count.
    pub threads: u32,
    /// Threads per core.
    pub threads_per_core: u32,
    /// Base frequency in MHz.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_mhz: Option<u32>,
    /// NUMA nodes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub numa_nodes: Vec<NumaNodeCapability>,
    /// CPU flags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<String>,
}

/// NUMA memory topology.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumaMemory {
    /// Node identifier.
    pub node_id: u32,
    /// Memory bytes.
    pub memory_bytes: u64,
    /// DIMM count where discoverable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimm_count: Option<u32>,
    /// Memory channels where discoverable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_channels: Option<u32>,
}

/// Memory topology.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MemoryTopology {
    /// Total bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
    /// Total GiB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_gb: Option<f64>,
    /// ECC state where discoverable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ecc: Option<bool>,
    /// DIMM count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimm_count: Option<u32>,
    /// Channels per socket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels_per_socket: Option<u32>,
    /// DIMM population string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimm_population: Option<String>,
    /// NUMA memory records.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub numa_nodes: Vec<NumaMemory>,
}

/// Storage capability.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StorageCapability {
    /// Device path.
    pub device: String,
    /// Model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Size bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    /// Size GiB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_gb: Option<f64>,
    /// Media type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// NUMA node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numa_node: Option<u32>,
}

/// Physical port capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NicPortCapability {
    /// Port index.
    pub port_index: u32,
    /// Linux netdev name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linux_netdev: Option<String>,
    /// VPP interface name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vpp_interface: Option<String>,
    /// Link state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_up: Option<bool>,
    /// Current speed in Gbps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_speed_gbps: Option<u32>,
    /// Supported speeds in Gbps.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_speeds_gbps: Vec<u32>,
    /// Media type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// Transceiver part number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transceiver_part_number: Option<String>,
    /// Supported FEC modes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_fec_modes: Vec<String>,
    /// Current FEC mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_fec_mode: Option<String>,
    /// Autonegotiation state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autoneg: Option<bool>,
    /// Maximum MTU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtu_max: Option<u32>,
    /// RX queues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rx_queues: Option<u32>,
    /// TX queues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_queues: Option<u32>,
    /// Maximum RX queues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_rx_queues: Option<u32>,
    /// Maximum TX queues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tx_queues: Option<u32>,
    /// RSS hash types.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rss_hash_types: Vec<String>,
    /// Supported offloads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_offloads: Vec<String>,
    /// Enabled offloads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enabled_offloads: Vec<String>,
    /// Support decision.
    pub support_status: SupportStatus,
    /// Reasons and limits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub support_reasons: Vec<String>,
}

/// NIC adapter capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NicCapability {
    /// Vendor.
    pub vendor: NicVendor,
    /// Model or best-known identity.
    pub model: String,
    /// Marketing name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing_name: Option<String>,
    /// Product SKU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_sku: Option<String>,
    /// PCI BDF.
    pub pci_bdf: String,
    /// PCI vendor ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pci_vendor_id: Option<String>,
    /// PCI device ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pci_device_id: Option<String>,
    /// PCI subsystem vendor ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pci_subsystem_vendor_id: Option<String>,
    /// PCI subsystem device ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pci_subsystem_device_id: Option<String>,
    /// Function role.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function_type: Option<FunctionType>,
    /// Parent PCI BDF.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_pci_bdf: Option<String>,
    /// Port count.
    pub port_count: u32,
    /// Supported port speeds.
    #[serde(default)]
    pub supported_port_speeds_gbps: Vec<u32>,
    /// Negotiated port speeds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub negotiated_port_speeds_gbps: Vec<u32>,
    /// PCIe generation (negotiated alias).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pcie_generation: Option<u32>,
    /// PCIe lanes (negotiated alias).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pcie_lanes: Option<u32>,
    /// PCIe maximum generation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pcie_max_generation: Option<u32>,
    /// PCIe maximum lanes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pcie_max_lanes: Option<u32>,
    /// PCIe negotiated generation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pcie_negotiated_generation: Option<u32>,
    /// PCIe negotiated lanes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pcie_negotiated_lanes: Option<u32>,
    /// PCIe root complex.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pcie_root_complex: Option<String>,
    /// NUMA node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numa_node: Option<u32>,
    /// Kernel driver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kernel_driver: Option<String>,
    /// Driver version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver_version: Option<String>,
    /// RDMA driver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rdma_driver: Option<String>,
    /// RDMA driver version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rdma_driver_version: Option<String>,
    /// rdma-core version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rdma_core_version: Option<String>,
    /// DPDK PMD.
    pub dpdk_pmd: DpdkPmd,
    /// DPDK version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dpdk_version: Option<String>,
    /// DPDK commit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dpdk_commit: Option<String>,
    /// VPP version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vpp_version: Option<String>,
    /// VPP commit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vpp_commit: Option<String>,
    /// Binding model.
    pub binding_mode: BindingMode,
    /// Firmware version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firmware_version: Option<String>,
    /// NVM version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nvm_version: Option<String>,
    /// DDP package type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ddp_package_type: Option<String>,
    /// DDP package version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ddp_package_version: Option<String>,
    /// DDP SHA-256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ddp_sha256: Option<String>,
    /// RX queues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rx_queues: Option<u32>,
    /// TX queues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_queues: Option<u32>,
    /// Maximum RX queues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_rx_queues: Option<u32>,
    /// Maximum TX queues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tx_queues: Option<u32>,
    /// RSS hash types.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rss_hash_types: Vec<String>,
    /// Offloads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offloads: Vec<String>,
    /// Enabled offloads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enabled_offloads: Vec<String>,
    /// Ports.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<NicPortCapability>,
    /// Support decision.
    pub support_status: SupportStatus,
    /// Reasons and limits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub support_reasons: Vec<String>,
    /// Support matrix identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_matrix_id: Option<String>,
    /// Support matrix version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_matrix_version: Option<String>,
    /// Support matrix digest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_matrix_sha256: Option<String>,
    /// Qualification record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualification_record: Option<String>,
    /// Observation time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observed_at: Option<String>,
    /// Observation sources.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub observation_sources: Vec<String>,
}

/// Versioned hardware snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HwcapsSnapshot {
    /// Schema version.
    pub schema_version: String,
    /// Probe version.
    pub probe_version: String,
    /// Generation time.
    pub generated_at: String,
    /// Inventory generation.
    pub inventory_generation: u64,
    /// Platform identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<PlatformIdentity>,
    /// CPU topology.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<CpuTopology>,
    /// Memory topology.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<MemoryTopology>,
    /// Storage.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub storage: Vec<StorageCapability>,
    /// Hugepages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hugepages: Option<BTreeMap<String, u64>>,
    /// NIC display strings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nics: Vec<String>,
    /// NIC capabilities.
    pub nic_capabilities: Vec<NicCapability>,
    /// Support matrix provenance.
    pub support_matrix: SupportMatrix,
    /// Overall support status.
    pub support_status: SupportStatus,
    /// Overall reasons.
    pub support_reasons: Vec<String>,
    /// Fail-closed admission decision.
    pub admission: AdmissionDecision,
    /// Discovery errors.
    pub discovery_errors: Vec<String>,
}

/// Dataplane admission decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmissionDecision {
    /// Whether forwarding admission is held.
    pub held: bool,
    /// Exact BDFs allowed to attach.
    pub allowed_bdfs: Vec<String>,
    /// Reasons for the decision.
    pub reasons: Vec<String>,
}

impl AdmissionDecision {
    /// Returns a fail-closed decision.
    #[must_use]
    pub fn held(reason: impl Into<String>) -> Self {
        Self {
            held: true,
            allowed_bdfs: Vec::new(),
            reasons: vec![reason.into()],
        }
    }
}
