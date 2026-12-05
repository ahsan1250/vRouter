//! Snapshot assembly, schema validation, atomic publication and admission decisions.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use tempfile::NamedTempFile;
use vrouter_common::error_codes;

use crate::discovery::{HostInventory, NetdevInventory, NicInventory};
use crate::matrix::{evaluate, MatrixError, SignedMatrix};
use crate::model::{
    AdmissionDecision, HwcapsSnapshot, NicCapability, NicPortCapability, NicVendor, SupportStatus,
    HWCAPS_SCHEMA_VERSION,
};

/// Built snapshot and the corresponding admission decision.
#[derive(Debug, Clone)]
pub struct SnapshotBuild {
    /// Snapshot ready for validation/publication.
    pub snapshot: HwcapsSnapshot,
    /// Fail-closed admission decision.
    pub admission: AdmissionDecision,
}

/// Snapshot assembly and publication failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SnapshotError {
    /// JSON serialization failed.
    #[error("snapshot serialization failed: {0}")]
    Serialize(String),
    /// Schema validation failed.
    #[error("snapshot schema validation failed: {0}")]
    Schema(String),
    /// Snapshot path has no parent.
    #[error("snapshot path has no parent directory")]
    InvalidPath,
    /// Filesystem operation failed.
    #[error("snapshot filesystem operation failed: {0}")]
    Io(String),
}

impl SnapshotError {
    /// Returns the registered error code.
    #[must_use]
    pub const fn code(&self) -> vrouter_common::ErrorCode {
        error_codes::VR_HW_1105
    }
}

/// Builds a snapshot from host inventory and an optional verified matrix.
#[must_use]
pub fn build_snapshot(
    inventory: &HostInventory,
    matrix: Option<&SignedMatrix>,
    matrix_error: Option<&MatrixError>,
    generated_at: String,
    inventory_generation: u64,
) -> SnapshotBuild {
    let mut discovery_errors = inventory.discovery_errors.clone();
    if let Some(error) = matrix_error {
        discovery_errors.push(format!("{}: {error}", error.code()));
    }
    let support_matrix = match matrix {
        Some(matrix) => matrix.provenance(),
        None => crate::model::SupportMatrix {
            id: "unavailable".to_owned(),
            version: "unavailable".to_owned(),
            sha256: "0".repeat(64),
            signature_key_id: "unavailable".to_owned(),
            signature_valid: false,
        },
    };
    let matrix_invalid = matrix.is_none() && matrix_error.is_some();
    let mut nics = Vec::new();
    let mut statuses = Vec::new();
    for nic in &inventory.nics {
        let mut evaluation = evaluate(nic, matrix);
        if matrix.is_none() {
            evaluation.status = if matrix_invalid {
                SupportStatus::Unsupported
            } else {
                SupportStatus::Unvalidated
            };
            evaluation.reasons.push(if matrix_invalid {
                "signed support matrix is unavailable or invalid".to_owned()
            } else {
                "signed support matrix not provided".to_owned()
            });
        }
        statuses.push(evaluation.status);
        nics.push(to_capability(
            nic,
            evaluation.status,
            evaluation.reasons,
            evaluation.device.as_ref(),
            matrix,
            &generated_at,
        ));
    }

    let mut support_reasons = Vec::new();
    let support_status = if matrix_invalid {
        SupportStatus::Unsupported
    } else if matrix.is_none() || nics.is_empty() {
        SupportStatus::Unvalidated
    } else {
        statuses
            .iter()
            .copied()
            .reduce(SupportStatus::worst)
            .unwrap_or(SupportStatus::Unvalidated)
    };
    if nics.is_empty() && matrix.is_some() {
        support_reasons.push("no Intel/NVIDIA Ethernet adapter discovered".to_owned());
    }
    if matrix.is_none() {
        support_reasons.push(if matrix_invalid {
            "forwarding admission held: no verified support matrix".to_owned()
        } else {
            "forwarding admission held: signed support matrix not provided".to_owned()
        });
    }
    let nics_display = nics
        .iter()
        .map(|nic| format!("{} ({})", nic.model, nic.pci_bdf))
        .collect();
    let mut snapshot = HwcapsSnapshot {
        schema_version: HWCAPS_SCHEMA_VERSION.to_owned(),
        probe_version: env!("CARGO_PKG_VERSION").to_owned(),
        generated_at,
        inventory_generation,
        platform: Some(inventory.platform.clone()),
        cpu: Some(inventory.cpu.clone()),
        memory: Some(inventory.memory.clone()),
        storage: Vec::new(),
        hugepages: if inventory.hugepages.is_empty() {
            None
        } else {
            Some(inventory.hugepages.clone())
        },
        nics: nics_display,
        nic_capabilities: nics,
        support_matrix,
        support_status,
        support_reasons,
        admission: AdmissionDecision::held("admission not evaluated"),
        discovery_errors,
    };
    let admission = admission_for(&snapshot);
    snapshot.admission = admission.clone();
    SnapshotBuild {
        snapshot,
        admission,
    }
}

/// Returns the fail-closed admission decision for a snapshot.
#[must_use]
pub fn admission_for(snapshot: &HwcapsSnapshot) -> AdmissionDecision {
    if !snapshot.support_matrix.signature_valid {
        return AdmissionDecision::held("support matrix is not signature-valid");
    }
    if snapshot.nic_capabilities.is_empty() {
        return AdmissionDecision::held("no supported NIC discovered");
    }
    if snapshot
        .nic_capabilities
        .iter()
        .any(|nic| !nic.support_status.is_admissible())
    {
        return AdmissionDecision::held("one or more NICs are not admitted");
    }
    AdmissionDecision {
        held: false,
        allowed_bdfs: snapshot
            .nic_capabilities
            .iter()
            .map(|nic| nic.pci_bdf.clone())
            .collect(),
        reasons: vec!["all discovered NICs are supported".to_owned()],
    }
}

fn to_capability(
    nic: &NicInventory,
    status: SupportStatus,
    reasons: Vec<String>,
    device: Option<&crate::matrix::MatrixDevice>,
    matrix: Option<&SignedMatrix>,
    generated_at: &str,
) -> NicCapability {
    let vendor = if nic.vendor_id == "8086" {
        NicVendor::Intel
    } else {
        NicVendor::NVIDIA
    };
    let model = device
        .map(|device| device.product_name.clone())
        .unwrap_or_else(|| format!("PCI {}:{}", nic.vendor_id, nic.device_id));
    let mut supported_speeds = device
        .map(|device| {
            let mut speeds = device.candidate_port_speeds_gbps.clone();
            speeds.extend(device.additional_lower_speed_modes_gbps.iter().copied());
            speeds.sort_unstable();
            speeds.dedup();
            speeds
                .into_iter()
                .filter(|speed| matches!(speed, 10 | 25 | 40 | 50 | 100 | 200 | 400))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut negotiated_speeds = nic
        .netdevs
        .iter()
        .filter_map(|netdev| netdev.speed_mbps.map(|speed| speed / 1000))
        .filter(|speed| matches!(speed, 1 | 10 | 25 | 40 | 50 | 100 | 200 | 400))
        .collect::<Vec<_>>();
    negotiated_speeds.sort_unstable();
    negotiated_speeds.dedup();
    if supported_speeds.is_empty() {
        supported_speeds = negotiated_speeds
            .iter()
            .copied()
            .filter(|speed| *speed != 1)
            .collect();
    }
    let ports = build_ports(nic, device, status, &reasons);
    let port_count = device
        .map(|device| device.port_count)
        .unwrap_or_else(|| u32::try_from(nic.netdevs.len()).unwrap_or(1).max(1));
    let provenance = matrix.map(SignedMatrix::provenance);
    NicCapability {
        vendor,
        model: model.clone(),
        marketing_name: device.map(|device| device.product_name.clone()),
        product_sku: device.and_then(|device| device.product_sku.clone()),
        pci_bdf: nic.bdf.as_str().to_owned(),
        pci_vendor_id: Some(nic.vendor_id.clone()),
        pci_device_id: Some(nic.device_id.clone()),
        pci_subsystem_vendor_id: nic.subsystem_vendor_id.clone(),
        pci_subsystem_device_id: nic.subsystem_device_id.clone(),
        function_type: Some(nic.function_type),
        parent_pci_bdf: nic.parent_pci_bdf.clone(),
        port_count,
        supported_port_speeds_gbps: supported_speeds,
        negotiated_port_speeds_gbps: negotiated_speeds,
        pcie_generation: nic.pcie_negotiated_generation,
        pcie_lanes: nic.pcie_negotiated_lanes,
        pcie_max_generation: nic.pcie_max_generation,
        pcie_max_lanes: nic.pcie_max_lanes,
        pcie_negotiated_generation: nic.pcie_negotiated_generation,
        pcie_negotiated_lanes: nic.pcie_negotiated_lanes,
        pcie_root_complex: None,
        numa_node: nic.numa_node,
        kernel_driver: nic.driver.clone(),
        driver_version: nic.driver_version.clone(),
        rdma_driver: None,
        rdma_driver_version: None,
        rdma_core_version: None,
        dpdk_pmd: nic.pmd,
        dpdk_version: None,
        dpdk_commit: None,
        vpp_version: None,
        vpp_commit: None,
        binding_mode: nic.binding_mode,
        firmware_version: nic.firmware_version.clone(),
        nvm_version: nic.nvm_version.clone(),
        ddp_package_type: None,
        ddp_package_version: nic.ddp_version.clone(),
        ddp_sha256: None,
        rx_queues: None,
        tx_queues: None,
        max_rx_queues: None,
        max_tx_queues: None,
        rss_hash_types: Vec::new(),
        offloads: Vec::new(),
        enabled_offloads: Vec::new(),
        ports,
        support_status: status,
        support_reasons: reasons,
        support_matrix_id: provenance.as_ref().map(|matrix| matrix.id.clone()),
        support_matrix_version: provenance.as_ref().map(|matrix| matrix.version.clone()),
        support_matrix_sha256: provenance.as_ref().map(|matrix| matrix.sha256.clone()),
        qualification_record: None,
        observed_at: Some(generated_at.to_owned()),
        observation_sources: vec!["sysfs".to_owned(), "procfs".to_owned()],
    }
}

fn build_ports(
    nic: &NicInventory,
    device: Option<&crate::matrix::MatrixDevice>,
    status: SupportStatus,
    reasons: &[String],
) -> Vec<NicPortCapability> {
    if nic.netdevs.is_empty() {
        let count = device.map(|device| device.port_count).unwrap_or(1).max(1);
        return (0..count)
            .map(|port_index| NicPortCapability {
                port_index,
                linux_netdev: None,
                vpp_interface: None,
                link_up: None,
                current_speed_gbps: None,
                supported_speeds_gbps: device
                    .map(|device| device.candidate_port_speeds_gbps.clone())
                    .unwrap_or_default(),
                media_type: None,
                transceiver_part_number: None,
                supported_fec_modes: Vec::new(),
                current_fec_mode: None,
                autoneg: None,
                mtu_max: None,
                rx_queues: None,
                tx_queues: None,
                max_rx_queues: None,
                max_tx_queues: None,
                rss_hash_types: Vec::new(),
                supported_offloads: Vec::new(),
                enabled_offloads: Vec::new(),
                support_status: status,
                support_reasons: reasons.to_vec(),
            })
            .collect();
    }
    nic.netdevs
        .iter()
        .enumerate()
        .map(|(index, netdev)| port_capability(index, netdev, device, status, reasons))
        .collect()
}

fn port_capability(
    index: usize,
    netdev: &NetdevInventory,
    device: Option<&crate::matrix::MatrixDevice>,
    status: SupportStatus,
    reasons: &[String],
) -> NicPortCapability {
    NicPortCapability {
        port_index: netdev
            .dev_port
            .unwrap_or_else(|| u32::try_from(index).unwrap_or(0)),
        linux_netdev: Some(netdev.ifname.clone()),
        vpp_interface: None,
        link_up: netdev.operstate.as_deref().map(|state| state == "up"),
        current_speed_gbps: netdev.speed_mbps.map(|speed| speed / 1000),
        supported_speeds_gbps: device
            .map(|device| device.candidate_port_speeds_gbps.clone())
            .unwrap_or_default(),
        media_type: None,
        transceiver_part_number: None,
        supported_fec_modes: Vec::new(),
        current_fec_mode: None,
        autoneg: None,
        mtu_max: netdev.mtu,
        rx_queues: None,
        tx_queues: None,
        max_rx_queues: None,
        max_tx_queues: None,
        rss_hash_types: Vec::new(),
        supported_offloads: Vec::new(),
        enabled_offloads: Vec::new(),
        support_status: status,
        support_reasons: reasons.to_vec(),
    }
}

/// Validates a snapshot against the canonical JSON Schema.
pub fn validate_snapshot(snapshot: &HwcapsSnapshot) -> Result<(), SnapshotError> {
    let schema: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/01-architecture/hwcaps-v1.schema.json"
    ))
    .map_err(|error| SnapshotError::Schema(error.to_string()))?;
    let instance = serde_json::to_value(snapshot)
        .map_err(|error| SnapshotError::Serialize(error.to_string()))?;
    let validator = jsonschema::validator_for(&schema)
        .map_err(|error| SnapshotError::Schema(error.to_string()))?;
    let errors: Vec<String> = validator
        .iter_errors(&instance)
        .map(|error| error.to_string())
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(SnapshotError::Schema(errors.join("; ")))
    }
}

/// Validates and atomically writes a snapshot (temp file + fsync + rename).
pub fn publish_snapshot(snapshot: &HwcapsSnapshot, path: &Path) -> Result<(), SnapshotError> {
    validate_snapshot(snapshot)?;
    let bytes = serde_json::to_vec_pretty(snapshot)
        .map_err(|error| SnapshotError::Serialize(error.to_string()))?;
    let parent = path.parent().ok_or(SnapshotError::InvalidPath)?;
    std::fs::create_dir_all(parent).map_err(|error| SnapshotError::Io(error.to_string()))?;
    let mut temp =
        NamedTempFile::new_in(parent).map_err(|error| SnapshotError::Io(error.to_string()))?;
    temp.write_all(&bytes)
        .map_err(|error| SnapshotError::Io(error.to_string()))?;
    temp.as_file()
        .sync_all()
        .map_err(|error| SnapshotError::Io(error.to_string()))?;
    temp.persist(path)
        .map_err(|error| SnapshotError::Io(error.error.to_string()))?;
    if let Ok(directory) = File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}
