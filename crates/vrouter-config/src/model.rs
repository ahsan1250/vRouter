//! Candidate configuration model and validation.

use std::collections::BTreeSet;

use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use vrouter_common::{error_codes, ErrorCode, InterfaceId};

use crate::error::ConfigError;

/// Candidate configuration schema version.
pub const CONFIG_SCHEMA_VERSION: &str = "vrouter.config/v1";

/// A complete candidate configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateConfig {
    /// Schema version.
    #[serde(default = "default_schema_version")]
    pub schema_version: String,
    /// Logical interfaces.
    #[serde(default)]
    pub interfaces: Vec<InterfaceConfig>,
    /// VRFs.
    #[serde(default)]
    pub vrfs: Vec<VrfConfig>,
}

fn default_schema_version() -> String {
    CONFIG_SCHEMA_VERSION.to_owned()
}

impl Default for CandidateConfig {
    fn default() -> Self {
        Self {
            schema_version: default_schema_version(),
            interfaces: Vec::new(),
            vrfs: vec![VrfConfig {
                id: 0,
                name: "default".to_owned(),
            }],
        }
    }
}

impl CandidateConfig {
    /// Parses JSON and performs schema validation.
    pub fn from_json(value: &str) -> Result<Self, ConfigError> {
        let config: Self =
            serde_json::from_str(value).map_err(|error| ConfigError::Schema(error.to_string()))?;
        let report = config.validate_schema();
        if report.is_valid() {
            Ok(config)
        } else {
            Err(ConfigError::Schema(report.to_string()))
        }
    }

    /// Serializes the candidate as JSON.
    pub fn to_json(&self) -> Result<String, ConfigError> {
        serde_json::to_string(self).map_err(|error| ConfigError::Schema(error.to_string()))
    }

    /// Runs schema and semantic validation.
    #[must_use]
    pub fn validate(&self) -> ValidationReport {
        let mut report = self.validate_schema();
        report.merge(self.validate_semantics());
        report
    }

    /// Validates field shapes and ranges.
    #[must_use]
    pub fn validate_schema(&self) -> ValidationReport {
        let mut report = ValidationReport::default();
        if self.schema_version != CONFIG_SCHEMA_VERSION {
            report.push(
                error_codes::VR_CFG_2001,
                "schema_version",
                format!("expected {CONFIG_SCHEMA_VERSION}"),
            );
        }
        for (index, interface) in self.interfaces.iter().enumerate() {
            let path = format!("interfaces[{index}]");
            if InterfaceId::new(interface.name.clone()).is_err() {
                report.push(
                    error_codes::VR_CFG_2001,
                    format!("{path}.name"),
                    "invalid interface name",
                );
            }
            if !(576..=9216).contains(&interface.mtu) {
                report.push(
                    error_codes::VR_CFG_2001,
                    format!("{path}.mtu"),
                    "MTU must be between 576 and 9216",
                );
            }
            for (address_index, address) in interface.addresses.iter().enumerate() {
                if address.parse::<IpNet>().is_err() {
                    report.push(
                        error_codes::VR_CFG_2001,
                        format!("{path}.addresses[{address_index}]"),
                        "invalid IP prefix",
                    );
                }
            }
        }
        for (index, vrf) in self.vrfs.iter().enumerate() {
            if vrf.name.trim().is_empty() {
                report.push(
                    error_codes::VR_CFG_2001,
                    format!("vrfs[{index}].name"),
                    "VRF name must not be empty",
                );
            }
        }
        report
    }

    /// Validates uniqueness and references.
    #[must_use]
    pub fn validate_semantics(&self) -> ValidationReport {
        let mut report = ValidationReport::default();
        let mut interface_names = BTreeSet::new();
        let mut addresses = BTreeSet::new();
        let vrf_ids: BTreeSet<_> = self.vrfs.iter().map(|vrf| vrf.id).collect();
        let mut vrf_names = BTreeSet::new();

        for (index, interface) in self.interfaces.iter().enumerate() {
            let path = format!("interfaces[{index}]");
            if !interface_names.insert(interface.name.clone()) {
                report.push(
                    error_codes::VR_CFG_2002,
                    format!("{path}.name"),
                    "duplicate interface name",
                );
            }
            if !vrf_ids.contains(&interface.vrf) {
                report.push(
                    error_codes::VR_CFG_2003,
                    format!("{path}.vrf"),
                    format!("VRF {} is not defined", interface.vrf),
                );
            }
            for address in &interface.addresses {
                if !addresses.insert(address.clone()) {
                    report.push(
                        error_codes::VR_CFG_2002,
                        format!("{path}.addresses"),
                        format!("duplicate address {address}"),
                    );
                }
            }
        }

        for (index, vrf) in self.vrfs.iter().enumerate() {
            if !vrf_names.insert(vrf.name.clone()) {
                report.push(
                    error_codes::VR_CFG_2002,
                    format!("vrfs[{index}].name"),
                    "duplicate VRF name",
                );
            }
        }
        let unique_ids: BTreeSet<_> = self.vrfs.iter().map(|vrf| vrf.id).collect();
        if unique_ids.len() != self.vrfs.len() {
            report.push(error_codes::VR_CFG_2002, "vrfs", "duplicate VRF identifier");
        }
        report
    }
}

/// Interface configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterfaceConfig {
    /// Interface name.
    pub name: String,
    /// VRF identifier.
    pub vrf: u32,
    /// MTU.
    pub mtu: u16,
    /// Administrative state.
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// IP prefixes.
    #[serde(default)]
    pub addresses: Vec<String>,
}

const fn default_enabled() -> bool {
    true
}

/// VRF configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VrfConfig {
    /// VRF identifier.
    pub id: u32,
    /// VRF name.
    pub name: String,
}

/// One validation issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    /// Registered error code.
    pub code: ErrorCode,
    /// Object path.
    pub path: String,
    /// Human-readable message.
    pub message: String,
}

/// Validation result.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationReport {
    /// Issues found.
    pub issues: Vec<ValidationIssue>,
}

impl ValidationReport {
    /// Returns true when no issues were found.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }

    pub(crate) fn push(
        &mut self,
        code: ErrorCode,
        path: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.issues.push(ValidationIssue {
            code,
            path: path.into(),
            message: message.into(),
        });
    }

    fn merge(&mut self, other: Self) {
        self.issues.extend(other.issues);
    }
}

impl std::fmt::Display for ValidationReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, issue) in self.issues.iter().enumerate() {
            if index > 0 {
                f.write_str("; ")?;
            }
            write!(f, "{} {}: {}", issue.code, issue.path, issue.message)?;
        }
        Ok(())
    }
}
