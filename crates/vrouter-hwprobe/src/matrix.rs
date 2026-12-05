//! Signed, versioned NIC support-matrix loading and exact-identity matching.

use std::collections::BTreeMap;

use ed25519_compact::{PublicKey, Signature};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use vrouter_common::{error_codes, ErrorCode};

use crate::discovery::NicInventory;
use crate::model::{SupportMatrix, SupportStatus};

/// Matrix file top level.
#[derive(Debug, Clone, Deserialize)]
pub struct SupportMatrixFile {
    /// File schema.
    pub schema: String,
    /// Matrix identifier.
    pub matrix_id: String,
    /// Matrix version.
    pub version: String,
    /// Signing key identifier.
    #[serde(default)]
    pub signature_key_id: Option<String>,
    /// Candidate devices.
    #[serde(default)]
    pub devices: Vec<MatrixDevice>,
}

/// Exact PCI identity in the matrix.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MatrixPciIdentity {
    /// PCI device ID.
    #[serde(default)]
    pub device_id: Option<String>,
    /// Subsystem vendor ID.
    #[serde(default)]
    pub subsystem_vendor_id: Option<String>,
    /// Subsystem device ID.
    #[serde(default)]
    pub subsystem_device_id: Option<String>,
    /// Capture status.
    #[serde(default)]
    pub status: Option<String>,
}

/// PCIe constraints in the matrix.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MatrixPcie {
    /// Expected generation.
    #[serde(default)]
    pub generation: Option<u32>,
    /// Expected lanes.
    #[serde(default)]
    pub lanes: Option<u32>,
    /// Accepted generation options.
    #[serde(default)]
    pub generation_options: Vec<u32>,
    /// Backward-compatible generation.
    #[serde(default)]
    pub backward_compatible_generation: Option<u32>,
}

/// Firmware identity in the matrix.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MatrixFirmware {
    /// NVM version.
    #[serde(default)]
    pub nvm: Option<String>,
    /// DDP package.
    #[serde(default)]
    pub ddp: Option<String>,
    /// Firmware version.
    #[serde(default)]
    pub version: Option<String>,
    /// RDMA stack.
    #[serde(default)]
    pub rdma_stack: Option<String>,
}

/// Host placement constraints.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct HostConstraints {
    /// Required NUMA node.
    #[serde(default)]
    pub numa_node: Option<u32>,
    /// Minimum negotiated PCIe generation.
    #[serde(default)]
    pub min_pcie_generation: Option<u32>,
    /// Minimum negotiated PCIe lanes.
    #[serde(default)]
    pub min_pcie_lanes: Option<u32>,
}

/// One matrix device row.
#[derive(Debug, Clone, Deserialize)]
pub struct MatrixDevice {
    /// Vendor.
    pub vendor: String,
    /// PCI vendor ID.
    pub pci_vendor_id: String,
    /// Product name.
    pub product_name: String,
    /// Product SKU.
    #[serde(default)]
    pub product_sku: Option<String>,
    /// Port count.
    pub port_count: u32,
    /// DPDK PMD.
    pub pmd: String,
    /// Candidate speeds.
    #[serde(default)]
    pub candidate_port_speeds_gbps: Vec<u32>,
    /// Additional lower speed modes.
    #[serde(default)]
    pub additional_lower_speed_modes_gbps: Vec<u32>,
    /// PCIe constraints.
    #[serde(default)]
    pub pcie: Option<MatrixPcie>,
    /// Firmware identity.
    #[serde(default)]
    pub firmware: Option<MatrixFirmware>,
    /// Exact PCI identity.
    #[serde(default)]
    pub pci_identity: Option<MatrixPciIdentity>,
    /// Qualification status.
    pub qualification_status: String,
    /// Whether dataplane attach is allowed.
    #[serde(default)]
    pub allow_dataplane_attach: bool,
    /// Host placement constraints.
    #[serde(default)]
    pub host_constraints: Option<HostConstraints>,
    /// Lifecycle note.
    #[serde(default)]
    pub lifecycle_note: Option<String>,
    /// Per-port mode validation flag.
    #[serde(default)]
    pub per_port_mode_validation_required: bool,
}

/// Verified support matrix.
#[derive(Debug, Clone)]
pub struct SignedMatrix {
    /// Parsed matrix.
    pub matrix: SupportMatrixFile,
    /// SHA-256 of the signed bytes.
    pub sha256: String,
    /// Trusted key identifier.
    pub key_id: String,
}

impl SignedMatrix {
    /// Returns snapshot provenance.
    #[must_use]
    pub fn provenance(&self) -> SupportMatrix {
        SupportMatrix {
            id: self.matrix.matrix_id.clone(),
            version: self.matrix.version.clone(),
            sha256: self.sha256.clone(),
            signature_key_id: self.key_id.clone(),
            signature_valid: true,
        }
    }
}

/// Trusted Ed25519 public keys.
#[derive(Default)]
pub struct TrustStore {
    keys: BTreeMap<String, PublicKey>,
}

impl TrustStore {
    /// Creates an empty trust store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a hex-encoded 32-byte Ed25519 public key.
    pub fn insert_hex(
        &mut self,
        key_id: impl Into<String>,
        public_key_hex: &str,
    ) -> Result<(), MatrixError> {
        let bytes = hex::decode(public_key_hex)
            .map_err(|error| MatrixError::KeyEncoding(error.to_string()))?;
        let key = PublicKey::from_slice(&bytes)
            .map_err(|error| MatrixError::KeyEncoding(error.to_string()))?;
        self.keys.insert(key_id.into(), key);
        Ok(())
    }
}

/// Matrix verification failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MatrixError {
    /// YAML could not be parsed.
    #[error("support matrix YAML invalid: {0}")]
    Yaml(String),
    /// Signature key ID is missing.
    #[error("support matrix has no signature_key_id")]
    MissingKeyId,
    /// Key ID is not trusted.
    #[error("support matrix key {0} is not trusted")]
    UnknownKeyId(String),
    /// Key or signature encoding is invalid.
    #[error("support matrix key/signature encoding invalid: {0}")]
    KeyEncoding(String),
    /// Signature does not verify.
    #[error("support matrix signature invalid")]
    InvalidSignature,
    /// The matrix has no devices.
    #[error("support matrix has no devices")]
    Empty,
}

impl MatrixError {
    /// Returns the registered error code.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        error_codes::VR_HW_1106
    }
}

/// Verifies a matrix and signature over the exact YAML bytes.
pub fn load_signed_matrix(
    matrix_bytes: &[u8],
    signature_hex: &str,
    trust: &TrustStore,
) -> Result<SignedMatrix, MatrixError> {
    let matrix: SupportMatrixFile = serde_yaml::from_slice(matrix_bytes)
        .map_err(|error| MatrixError::Yaml(error.to_string()))?;
    if matrix.devices.is_empty() {
        return Err(MatrixError::Empty);
    }
    let key_id = matrix
        .signature_key_id
        .clone()
        .ok_or(MatrixError::MissingKeyId)?;
    let key = trust
        .keys
        .get(&key_id)
        .ok_or_else(|| MatrixError::UnknownKeyId(key_id.clone()))?;
    let signature_bytes =
        hex::decode(signature_hex).map_err(|error| MatrixError::KeyEncoding(error.to_string()))?;
    let signature = Signature::from_slice(&signature_bytes)
        .map_err(|error| MatrixError::KeyEncoding(error.to_string()))?;
    key.verify(matrix_bytes, &signature)
        .map_err(|_| MatrixError::InvalidSignature)?;
    let sha256 = hex::encode(Sha256::digest(matrix_bytes));
    Ok(SignedMatrix {
        matrix,
        sha256,
        key_id,
    })
}

/// Result of exact matrix matching.
#[derive(Debug, Clone)]
pub struct SupportEvaluation {
    /// Decision.
    pub status: SupportStatus,
    /// Reasons and limits.
    pub reasons: Vec<String>,
    /// Matched row.
    pub device: Option<MatrixDevice>,
}

/// Evaluates a NIC against a verified matrix.
#[must_use]
pub fn evaluate(nic: &NicInventory, matrix: Option<&SignedMatrix>) -> SupportEvaluation {
    let Some(matrix) = matrix else {
        return SupportEvaluation {
            status: SupportStatus::Unvalidated,
            reasons: vec![format!(
                "{}: signed support matrix unavailable",
                error_codes::VR_HW_1106
            )],
            device: None,
        };
    };
    let matched = matrix
        .matrix
        .devices
        .iter()
        .find(|device| exact_identity_match(device, nic));
    let Some(device) = matched else {
        return SupportEvaluation {
            status: SupportStatus::Unvalidated,
            reasons: vec!["no exact PCI device/subsystem identity match".to_owned()],
            device: None,
        };
    };

    let mut reasons = Vec::new();
    if nic.pcie_negotiated_generation.is_none() || nic.pcie_negotiated_lanes.is_none() {
        reasons.push(format!(
            "{}: negotiated PCIe speed/width unavailable",
            error_codes::VR_HW_1105
        ));
    }
    if nic.numa_node.is_none() {
        reasons.push(format!(
            "{}: NUMA locality unknown",
            error_codes::VR_HW_1203
        ));
    }
    if device.pmd != pmd_name(nic) {
        return SupportEvaluation {
            status: SupportStatus::Unsupported,
            reasons: vec![format!(
                "matrix PMD {} does not match discovered PMD {}",
                device.pmd,
                pmd_name(nic)
            )],
            device: Some(device.clone()),
        };
    }
    if let Some(constraints) = &device.host_constraints {
        if let Some(expected) = constraints.numa_node {
            if nic.numa_node != Some(expected) {
                return SupportEvaluation {
                    status: SupportStatus::Unsupported,
                    reasons: vec![format!(
                        "{}: expected NUMA node {expected}, observed {:?}",
                        error_codes::VR_HW_1203,
                        nic.numa_node
                    )],
                    device: Some(device.clone()),
                };
            }
        }
        if let Some(minimum) = constraints.min_pcie_generation {
            match nic.pcie_negotiated_generation {
                Some(observed) if observed >= minimum => {}
                Some(observed) => {
                    return SupportEvaluation {
                        status: SupportStatus::Unsupported,
                        reasons: vec![format!(
                            "{}: PCIe generation {observed} below qualified minimum {minimum}",
                            error_codes::VR_HW_1202
                        )],
                        device: Some(device.clone()),
                    }
                }
                None => {
                    return SupportEvaluation {
                        status: SupportStatus::Unvalidated,
                        reasons,
                        device: Some(device.clone()),
                    }
                }
            }
        }
        if let Some(minimum) = constraints.min_pcie_lanes {
            match nic.pcie_negotiated_lanes {
                Some(observed) if observed >= minimum => {}
                Some(observed) => {
                    return SupportEvaluation {
                        status: SupportStatus::Unsupported,
                        reasons: vec![format!(
                            "{}: PCIe lanes {observed} below qualified minimum {minimum}",
                            error_codes::VR_HW_1202
                        )],
                        device: Some(device.clone()),
                    }
                }
                None => {
                    return SupportEvaluation {
                        status: SupportStatus::Unvalidated,
                        reasons,
                        device: Some(device.clone()),
                    }
                }
            }
        }
    }

    let status = match device.qualification_status.as_str() {
        "supported" if device.allow_dataplane_attach => SupportStatus::Supported,
        "supported_with_limits" if device.allow_dataplane_attach => {
            SupportStatus::SupportedWithLimits
        }
        "candidate" => SupportStatus::Candidate,
        "unsupported" => SupportStatus::Unsupported,
        "supported" | "supported_with_limits" => {
            reasons.push("matrix does not allow dataplane attach".to_owned());
            SupportStatus::Unsupported
        }
        _ => SupportStatus::Unvalidated,
    };
    if status == SupportStatus::Candidate {
        reasons.push("candidate row; qualification evidence incomplete".to_owned());
    }
    if status == SupportStatus::SupportedWithLimits {
        reasons.push("exact row has explicit enforceable limits".to_owned());
    }
    SupportEvaluation {
        status,
        reasons,
        device: Some(device.clone()),
    }
}

fn exact_identity_match(device: &MatrixDevice, nic: &NicInventory) -> bool {
    let Some(identity) = &device.pci_identity else {
        return false;
    };
    device.pci_vendor_id.eq_ignore_ascii_case(&nic.vendor_id)
        && identity
            .device_id
            .as_deref()
            .is_some_and(|value| value.eq_ignore_ascii_case(&nic.device_id))
        && identity
            .subsystem_vendor_id
            .as_deref()
            .is_some_and(|value| {
                nic.subsystem_vendor_id
                    .as_deref()
                    .is_some_and(|observed| value.eq_ignore_ascii_case(observed))
            })
        && identity
            .subsystem_device_id
            .as_deref()
            .is_some_and(|value| {
                nic.subsystem_device_id
                    .as_deref()
                    .is_some_and(|observed| value.eq_ignore_ascii_case(observed))
            })
}

fn pmd_name(nic: &NicInventory) -> &'static str {
    match nic.pmd {
        crate::model::DpdkPmd::Ixgbe => "ixgbe",
        crate::model::DpdkPmd::I40e => "i40e",
        crate::model::DpdkPmd::Ice => "ice",
        crate::model::DpdkPmd::Mlx5 => "mlx5",
    }
}
