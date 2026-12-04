use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const RUNTIME_SCHEMA: &str = "vrouter.hwcap.runtime/v1";

/// Merge host facts with the VPP-owned DPDK inventory and exact signed matrix.
/// Only explicitly requested BDFs can be admitted; an empty allow-list is denied.
pub fn reconcile(
    host: &Value,
    runtime: &Value,
    matrix_payload: Option<&Value>,
    signature_valid: bool,
    required_bdfs: &[String],
) -> Result<Value> {
    if runtime.get("schema_version").and_then(Value::as_str) != Some(RUNTIME_SCHEMA) {
        bail!("unsupported or missing VPP runtime inventory schema");
    }
    if required_bdfs.is_empty() {
        bail!("forwarding admission denied: configured required BDF allow-list is empty");
    }
    if !signature_valid || matrix_payload.is_none() {
        bail!("forwarding admission denied: no verified signed support-matrix payload");
    }
    let payload = matrix_payload.context("verified support-matrix payload missing")?;
    if payload.get("schema_version").and_then(Value::as_str)
        != Some("vrouter.nic-support-matrix/v1")
    {
        bail!("unsupported signed support-matrix payload schema");
    }

    let host_nics = host
        .get("nic_capabilities")
        .and_then(Value::as_array)
        .context("host snapshot has no nic_capabilities array")?;
    let runtime_ports = runtime
        .get("ports")
        .and_then(Value::as_array)
        .context("runtime inventory has no ports array")?;

    let mut host_by_bdf = BTreeMap::new();
    for nic in host_nics {
        let bdf = required_string(nic, "pci_bdf")?.to_ascii_lowercase();
        if host_by_bdf.insert(bdf.clone(), nic).is_some() {
            bail!("duplicate host PCI BDF: {bdf}");
        }
    }

    let mut runtime_by_bdf = BTreeMap::new();
    for port in runtime_ports {
        if port.get("pci_bdf_known").and_then(Value::as_bool) != Some(true) {
            continue;
        }
        let bdf = required_string(port, "pci_bdf")?.to_ascii_lowercase();
        if runtime_by_bdf.insert(bdf.clone(), port).is_some() {
            bail!("ambiguous duplicate VPP runtime PCI BDF: {bdf}");
        }
    }

    let devices = payload
        .get("devices")
        .and_then(Value::as_array)
        .context("signed support matrix has no devices array")?;
    let release = payload
        .get("release_tuple")
        .context("signed support matrix has no release_tuple")?;

    let mut output = host.clone();
    let output_nics = output
        .get_mut("nic_capabilities")
        .and_then(Value::as_array_mut)
        .context("mutable host NIC inventory missing")?;
    let required: BTreeSet<String> = required_bdfs
        .iter()
        .map(|bdf| bdf.to_ascii_lowercase())
        .collect();
    if required.len() != required_bdfs.len() {
        bail!("configured required BDF allow-list contains duplicates");
    }

    let mut admitted = Vec::new();
    let mut blocked = Vec::new();

    for bdf in &required {
        if !host_by_bdf.contains_key(bdf) {
            blocked.push(json!({"pci_bdf":bdf,"reason":"required BDF absent from host inventory"}));
        }
        if !runtime_by_bdf.contains_key(bdf) {
            blocked.push(json!({"pci_bdf":bdf,"reason":"required BDF absent or unidentified in VPP runtime inventory"}));
        }
    }

    for nic in output_nics.iter_mut() {
        let bdf = required_string(nic, "pci_bdf")?.to_ascii_lowercase();
        if !required.contains(&bdf) {
            nic["support_status"] = json!("unvalidated");
            nic["support_reasons"] =
                json!(["Not included in the explicit forwarding BDF allow-list."]);
            continue;
        }
        let Some(port) = runtime_by_bdf.get(&bdf) else {
            nic["support_status"] = json!("unvalidated");
            nic["support_reasons"] =
                json!(["VPP runtime inventory is missing or cannot identify this BDF."]);
            continue;
        };

        merge_runtime_facts(nic, port);
        let record = devices
            .iter()
            .find(|record| exact_record_match(nic, port, record, release, runtime));
        match record {
            None => {
                nic["support_status"] = json!("unvalidated");
                nic["support_reasons"] = json!(["No exact signed matrix record matches PCI identity, SKU, firmware, kernel/driver, PMD, DPDK, VPP and release tuple."]);
                blocked.push(
                    json!({"pci_bdf":bdf,"reason":"exact signed support-matrix tuple not found"}),
                );
            }
            Some(record) => {
                let status = record
                    .get("support_status")
                    .and_then(Value::as_str)
                    .unwrap_or("unsupported");
                let restrictions = record
                    .get("restrictions")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut reasons = Vec::new();
                if status == "unsupported" {
                    reasons.push(
                        "Exact signed support-matrix record explicitly denies this tuple."
                            .to_owned(),
                    );
                } else if status == "supported" && restrictions.is_empty() {
                    nic["support_status"] = json!("supported");
                    nic["support_reasons"] = json!([]);
                    nic["support_matrix_id"] = payload["matrix_id"].clone();
                    nic["support_matrix_version"] = payload["version"].clone();
                    admitted.push(bdf.clone());
                    continue;
                } else if status == "supported_with_limits" && restrictions.is_empty() {
                    nic["support_status"] = json!("supported_with_limits");
                    nic["support_reasons"] = json!([]);
                    nic["support_matrix_id"] = payload["matrix_id"].clone();
                    nic["support_matrix_version"] = payload["version"].clone();
                    admitted.push(bdf.clone());
                    continue;
                } else {
                    reasons.push("Matrix restrictions are present but no enforcement policy is wired into admission yet.".to_owned());
                }
                nic["support_status"] = json!(if status == "unsupported" {
                    "unsupported"
                } else {
                    "unvalidated"
                });
                nic["support_reasons"] = json!(reasons);
                blocked.push(json!({"pci_bdf":bdf,"reason":reasons[0]}));
            }
        }
    }

    admitted.sort();
    blocked.sort_by(|a, b| a["pci_bdf"].as_str().cmp(&b["pci_bdf"].as_str()));
    let all_admitted = admitted.len() == required.len() && blocked.is_empty();
    output["generated_at"] = json!(chrono::Utc::now().to_rfc3339());
    let prior_generation = host
        .get("inventory_generation")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    output["inventory_generation"] = json!(prior_generation.saturating_add(1));
    output["runtime_inventory"] = runtime.clone();
    output["admission"] = json!({
        "decision": if all_admitted {"allow"} else {"deny"},
        "allowed_bdfs": if all_admitted { admitted.clone() } else { Vec::<String>::new() },
        "required_bdfs": required.iter().cloned().collect::<Vec<_>>(),
        "blocked": blocked,
        "matrix_signature_valid": signature_valid
    });
    output["support_status"] = json!(if all_admitted {
        "supported"
    } else {
        "unvalidated"
    });
    output["support_reasons"] = json!(if all_admitted {
        Vec::<String>::new()
    } else {
        vec!["One or more explicitly required forwarding NICs failed exact runtime qualification; forwarding admission remains denied.".to_owned()]
    });
    Ok(output)
}

fn merge_runtime_facts(nic: &mut Value, port: &Value) {
    let mut facts = serde_json::Map::new();
    for field in [
        "port_id",
        "device_name",
        "driver_name",
        "dpdk_pmd",
        "dpdk_version",
        "link_state_known",
        "current_speed_known",
        "queues_known",
        "rx_queues",
        "tx_queues",
        "max_rx_queues",
        "max_tx_queues",
        "speed_capa",
        "link_speed_mbps",
        "link_up",
        "rx_offload_capa",
        "tx_offload_capa",
        "rss_hash_types",
    ] {
        if let Some(value) = port.get(field) {
            facts.insert(field.to_owned(), value.clone());
        }
    }
    facts.insert("observed".to_owned(), json!(true));
    nic["runtime"] = Value::Object(facts);
}

fn exact_record_match(
    nic: &Value,
    port: &Value,
    record: &Value,
    release: &Value,
    runtime: &Value,
) -> bool {
    let fields = [
        ("vendor_id", nic, "pci_vendor_id"),
        ("device_id", nic, "pci_device_id"),
        ("subsystem_vendor_id", nic, "pci_subsystem_vendor_id"),
        ("subsystem_device_id", nic, "pci_subsystem_device_id"),
        ("product_sku", nic, "product_sku"),
        ("firmware_version", nic, "firmware_version"),
        ("kernel_driver", nic, "kernel_driver"),
        ("driver_version", nic, "driver_version"),
        ("dpdk_pmd", port, "dpdk_pmd"),
        ("dpdk_version", port, "dpdk_version"),
    ];
    if fields.iter().any(|(matrix_key, source, source_key)| {
        record.get(*matrix_key).and_then(Value::as_str)
            != source.get(*source_key).and_then(Value::as_str)
    }) {
        return false;
    }
    let vpp_version = runtime.get("vpp_version").and_then(Value::as_str);
    let kernel_release = runtime.get("kernel_release").and_then(Value::as_str);
    record.get("vpp_version").and_then(Value::as_str) == vpp_version
        && release.get("kernel").and_then(Value::as_str) == kernel_release
        && release.get("dpdk").and_then(Value::as_str)
            == port.get("dpdk_version").and_then(Value::as_str)
        && release.get("vpp").and_then(Value::as_str) == vpp_version
        && pcie_meets_minimum(nic, record)
}

fn pcie_meets_minimum(nic: &Value, record: &Value) -> bool {
    let min_generation = record.get("min_pcie_generation").and_then(Value::as_u64);
    let min_lanes = record.get("min_pcie_lanes").and_then(Value::as_u64);
    if min_generation.is_none() && min_lanes.is_none() {
        return true;
    }
    let generation = nic
        .get("pcie_negotiated_generation")
        .and_then(Value::as_u64);
    let lanes = nic.get("pcie_negotiated_lanes").and_then(Value::as_u64);
    match (min_generation, min_lanes, generation, lanes) {
        (Some(g), Some(l), Some(actual_g), Some(actual_l)) => actual_g >= g && actual_l >= l,
        (Some(g), None, Some(actual_g), _) => actual_g >= g,
        (None, Some(l), _, Some(actual_l)) => actual_l >= l,
        _ => false,
    }
}

fn required_string<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .with_context(|| format!("required string field '{key}' missing"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host_fixture() -> Value {
        json!({
            "schema_version":"vrouter.hwcaps/v1","probe_version":"0.1.0",
            "generated_at":"2026-12-04T00:00:00Z","inventory_generation":1,
            "support_matrix":{"id":"test","version":"1","generation":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","signature_key_id":"test-key","signature_valid":true},
            "support_status":"unvalidated","support_reasons":[],"discovery_errors":[],
            "nic_capabilities":[{
                "vendor":"Intel","model":"Test NIC","pci_bdf":"0000:01:00.0",
                "pci_vendor_id":"8086","pci_device_id":"1592",
                "pci_subsystem_vendor_id":"8086","pci_subsystem_device_id":"0001",
                "product_sku":"SKU-A","firmware_version":"1.2","kernel_driver":"ice",
                "driver_version":"1.0","pcie_negotiated_generation":4,"pcie_negotiated_lanes":16,
                "port_count":1,"supported_port_speeds_gbps":[100],"dpdk_pmd":"unknown",
                "binding_mode":"vfio-pci","support_status":"unvalidated","support_reasons":[]
            }]
        })
    }

    fn runtime_fixture() -> Value {
        json!({"schema_version":RUNTIME_SCHEMA,"kernel_release":"6.8.0","vpp_version":"26.10",
            "ports":[{"pci_bdf_known":true,"pci_bdf":"0000:01:00.0","dpdk_pmd":"ice","dpdk_version":"26.07.0","port_id":0}]})
    }

    fn matrix_fixture() -> Value {
        json!({"schema_version":"vrouter.nic-support-matrix/v1","matrix_id":"test","version":"1","generation":1,
            "release_tuple":{"kernel":"6.8.0","dpdk":"26.07.0","vpp":"26.10"},
            "devices":[{
                "vendor_id":"8086","device_id":"1592","subsystem_vendor_id":"8086","subsystem_device_id":"0001",
                "product_sku":"SKU-A","firmware_version":"1.2","kernel_driver":"ice","driver_version":"1.0",
                "dpdk_pmd":"ice","dpdk_version":"26.07.0","vpp_version":"26.10",
                "support_status":"supported","evidence_refs":[]
            }]
        })
    }

    #[test]
    fn admits_only_exact_signed_runtime_tuple() {
        let result = reconcile(
            &host_fixture(),
            &runtime_fixture(),
            Some(&matrix_fixture()),
            true,
            &["0000:01:00.0".to_owned()],
        )
        .unwrap();
        assert_eq!(result["admission"]["decision"], "allow");
        assert_eq!(result["admission"]["allowed_bdfs"][0], "0000:01:00.0");
        assert_eq!(result["nic_capabilities"][0]["support_status"], "supported");
        let schema_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/01-architecture/hwcaps-v1.schema.json");
        let schema: Value = serde_json::from_slice(&std::fs::read(schema_path).unwrap()).unwrap();
        crate::snapshot::validate_snapshot(&schema, &result).unwrap();
    }

    #[test]
    fn denies_empty_allow_list_and_unsigned_matrix() {
        assert!(reconcile(
            &host_fixture(),
            &runtime_fixture(),
            Some(&matrix_fixture()),
            true,
            &[]
        )
        .is_err());
        assert!(reconcile(
            &host_fixture(),
            &runtime_fixture(),
            Some(&matrix_fixture()),
            false,
            &["0000:01:00.0".to_owned()]
        )
        .is_err());
    }

    #[test]
    fn denies_missing_runtime_and_duplicate_bdf() {
        let mut runtime = runtime_fixture();
        runtime["ports"] = json!([]);
        let denied = reconcile(
            &host_fixture(),
            &runtime,
            Some(&matrix_fixture()),
            true,
            &["0000:01:00.0".to_owned()],
        )
        .unwrap();
        assert_eq!(denied["admission"]["decision"], "deny");

        let mut runtime = runtime_fixture();
        let port = runtime["ports"][0].clone();
        runtime["ports"].as_array_mut().unwrap().push(port);
        assert!(reconcile(
            &host_fixture(),
            &runtime,
            Some(&matrix_fixture()),
            true,
            &["0000:01:00.0".to_owned()]
        )
        .is_err());
    }

    #[test]
    fn denies_tuple_mismatch_and_unenforced_restrictions() {
        let mut runtime = runtime_fixture();
        runtime["ports"][0]["dpdk_version"] = json!("26.11.0");
        let denied = reconcile(
            &host_fixture(),
            &runtime,
            Some(&matrix_fixture()),
            true,
            &["0000:01:00.0".to_owned()],
        )
        .unwrap();
        assert_eq!(denied["admission"]["decision"], "deny");

        let mut matrix = matrix_fixture();
        matrix["devices"][0]["restrictions"] = json!(["requires queue cap 8"]);
        let denied = reconcile(
            &host_fixture(),
            &runtime_fixture(),
            Some(&matrix),
            true,
            &["0000:01:00.0".to_owned()],
        )
        .unwrap();
        assert_eq!(denied["admission"]["decision"], "deny");
    }
}
