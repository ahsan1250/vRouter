use anyhow::{bail, Context, Result};
use chrono::Utc;
use serde_json::{json, Value};
use std::{fs, io::Write, path::Path};

use crate::discovery::HostInventory;
use crate::matrix::MatrixMetadata;

pub fn next_generation(path: &Path) -> u64 {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|v| v.get("inventory_generation").and_then(Value::as_u64))
        .unwrap_or(0)
        .saturating_add(1)
}

pub fn build_host_snapshot(host: HostInventory, generation: u64, matrix: MatrixMetadata) -> Value {
    let overall_status = "unvalidated";
    json!({
        "schema_version": "vrouter.hwcaps/v1",
        "probe_version": env!("CARGO_PKG_VERSION"),
        "generated_at": Utc::now().to_rfc3339(),
        "inventory_generation": generation,
        "platform": host.platform,
        "cpu": host.cpu,
        "memory": host.memory,
        "hugepages": host.hugepages,
        "storage": host.storage,
        "nics": host.nics.iter().map(|nic| format!("{} ({})", nic["model"].as_str().unwrap_or("unknown"), nic["pci_bdf"].as_str().unwrap_or("unknown"))).collect::<Vec<_>>(),
        "nic_capabilities": host.nics,
        "support_matrix": matrix.as_json(),
        "support_status": overall_status,
        "support_reasons": ["Host-only inventory is not production NIC qualification. VPP runtime facts and exact tuple matching are required before any NIC can be promoted."],
        "discovery_errors": host.discovery_errors,
        "observation_sources": ["linux.sysfs", "linux.procfs"]
    })
}

pub fn validate_snapshot(schema: &Value, snapshot: &Value) -> Result<()> {
    let validator = jsonschema::validator_for(schema).context("compile hwcaps JSON Schema")?;
    let errors: Vec<String> = validator
        .iter_errors(snapshot)
        .map(|e| format!("{}: {}", e.instance_path, e))
        .collect();
    if !errors.is_empty() {
        bail!(
            "hwcaps snapshot failed schema validation: {}",
            errors.join("; ")
        );
    }
    Ok(())
}

pub fn write_atomic(path: &Path, value: &Value) -> Result<()> {
    let parent = path.parent().context("snapshot path has no parent")?;
    fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    let file_name = path
        .file_name()
        .context("snapshot path has no filename")?
        .to_string_lossy();
    let temp = parent.join(format!(".{file_name}.{}.tmp", std::process::id()));
    let bytes = serde_json::to_vec_pretty(value)?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .with_context(|| format!("create temporary snapshot {}", temp.display()))?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    fs::rename(&temp, path).with_context(|| format!("atomically replace {}", path.display()))?;
    if let Ok(dir) = fs::File::open(parent) {
        let _ = dir.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::HostInventory;
    use std::path::PathBuf;
    use tempfile::tempdir;

    #[test]
    fn host_snapshot_is_always_unvalidated_without_signed_matrix() {
        let host = HostInventory {
            platform: json!({}),
            cpu: json!({}),
            memory: json!({}),
            hugepages: json!({}),
            storage: vec![],
            nics: vec![],
            discovery_errors: vec![],
        };
        let value = build_host_snapshot(host, 1, MatrixMetadata::not_installed());
        assert_eq!(value["support_status"], "unvalidated");
        assert_eq!(value["support_matrix"]["signature_valid"], false);
    }

    #[test]
    fn host_snapshot_matches_repository_schema() {
        let schema_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/01-architecture/hwcaps-v1.schema.json");
        let schema: Value = serde_json::from_slice(&fs::read(schema_path).unwrap()).unwrap();
        let host = HostInventory {
            platform: json!({}),
            cpu: json!({
                "architecture":"x86_64","socket_count":0,"sockets":[],
                "physical_cores":0,"logical_cpus":0,"threads_per_core":0,
                "numa_nodes":[],"cpu_flags":[]
            }),
            memory: json!({"total_bytes":0,"numa_nodes":[]}),
            hugepages: json!({}),
            storage: vec![],
            nics: vec![json!({
                "vendor":"Unknown","model":"PCI Ethernet controller 1234:5678",
                "pci_bdf":"0000:01:00.0","pci_vendor_id":"1234","pci_device_id":"5678",
                "pci_subsystem_vendor_id":"1234","pci_subsystem_device_id":"5678",
                "function_type":"unknown","port_count":1,"supported_port_speeds_gbps":[],
                "negotiated_port_speeds_gbps":[],"dpdk_pmd":"unknown","binding_mode":"unknown",
                "kernel_driver":"unbound","support_status":"unvalidated",
                "support_reasons":["test fixture"],"ports":[{
                    "port_index":0,"link_up":false,"supported_speeds_gbps":[],
                    "support_status":"unvalidated","support_reasons":["test fixture"]
                }]
            })],
            discovery_errors: vec![],
        };
        let value = build_host_snapshot(host, 1, MatrixMetadata::not_installed());
        validate_snapshot(&schema, &value).unwrap();
    }

    #[test]
    fn writes_snapshot_atomically() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("hwcaps.json");
        let value = json!({"inventory_generation": 7});
        write_atomic(&path, &value).unwrap();
        let read: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(read["inventory_generation"], 7);
    }
}
