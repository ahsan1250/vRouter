//! Phase B VPP/DPDK runtime capability join.
//!
//! TODO(P0-later: implement after the read-only `vrouter-hwcap` VPP plugin is authorized and its
//! versioned binary API is available; phase A must not open a NIC owned by VPP.)

/// Runtime NIC facts reported by the future VPP hwcap plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeNicCapability {
    /// Exact PCI BDF.
    pub pci_bdf: String,
    /// DPDK PMD name.
    pub pmd: String,
    /// DPDK build version.
    pub dpdk_version: Option<String>,
    /// VPP build version.
    pub vpp_version: Option<String>,
}

/// Runtime capability collection failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuntimeError {
    /// Runtime source is not available.
    #[error("VPP runtime capability source unavailable: {0}")]
    Unavailable(String),
}

/// Phase B runtime capability source.
///
/// TODO(P0-later: only implement behind the authorized VPP binary API boundary.)
pub trait RuntimeCapabilitySource {
    /// Collects runtime facts from the VPP-owned process.
    fn collect_runtime_capabilities(&self) -> Result<Vec<RuntimeNicCapability>, RuntimeError>;
}
