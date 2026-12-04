mod discovery;
mod matrix;
mod reconcile;
mod snapshot;
mod vpp_api;

use anyhow::{bail, Context, Result};
use clap::{Parser, ValueEnum};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Phase {
    Host,
    Runtime,
    AdmissionCheck,
}

#[derive(Debug, Parser)]
#[command(
    name = "vrouter-hwprobe",
    version,
    about = "Read-only vRouter hardware capability discovery"
)]
struct Args {
    #[arg(long, value_enum, default_value_t = Phase::Host)]
    phase: Phase,
    #[arg(long, default_value = "/sys")]
    sysfs_root: PathBuf,
    #[arg(long, default_value = "/proc")]
    proc_root: PathBuf,
    #[arg(long, default_value = "/run/vrouter/hwcaps-host.json")]
    output: PathBuf,
    #[arg(long, default_value = "/run/vrouter/hwcaps.json")]
    runtime_output: PathBuf,
    #[arg(long, default_value = "/run/vrouter/hwcaps-host.json")]
    host_snapshot: PathBuf,
    #[arg(long, default_value = "/usr/libexec/vrouter/vrouter-vpp-api-bridge")]
    vpp_api_bridge: PathBuf,
    #[arg(long, default_value = "/run/vpp/api.sock")]
    vpp_api_socket: PathBuf,
    #[arg(long, default_value_t = 10)]
    api_timeout_seconds: u64,
    #[arg(long = "required-bdf", value_name = "PCI_BDF")]
    required_bdf: Vec<String>,
    #[arg(long)]
    required_bdf_file: Option<PathBuf>,
    #[arg(long, default_value = "/run/vrouter/hwcaps.json")]
    runtime_snapshot: PathBuf,
    #[arg(long, default_value_t = 30)]
    max_snapshot_age_seconds: u64,
    #[arg(long, default_value = "/etc/vrouter/hwcaps-v1.schema.json")]
    schema: PathBuf,
    #[arg(long)]
    matrix_envelope: Option<PathBuf>,
    #[arg(long, default_value = "/etc/vrouter/trust")]
    trusted_key_dir: PathBuf,
    #[arg(long, default_value = "/var/lib/vrouter/hw-support-matrix-state.json")]
    matrix_state: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    match args.phase {
        Phase::Host => run_host(args),
        Phase::Runtime => run_runtime(args),
        Phase::AdmissionCheck => run_admission_check(args),
    }
}

fn run_host(args: Args) -> Result<()> {
    let schema_bytes =
        fs::read(&args.schema).with_context(|| format!("read schema {}", args.schema.display()))?;
    let schema: serde_json::Value =
        serde_json::from_slice(&schema_bytes).context("parse hwcaps JSON Schema")?;

    let inventory = discovery::discover(&args.sysfs_root, &args.proc_root)?;
    let matrix = match args.matrix_envelope.as_deref() {
        Some(path) => {
            let verified = matrix::verify_envelope(path, &args.trusted_key_dir)?;
            matrix::check_and_persist_generation(&verified, &args.matrix_state)?;
            verified
        }
        None => matrix::MatrixMetadata::not_installed(),
    };
    let generation = snapshot::next_generation(&args.output);
    let value = snapshot::build_host_snapshot(inventory, generation, matrix);
    snapshot::validate_snapshot(&schema, &value)?;
    snapshot::write_atomic(&args.output, &value)?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

fn run_runtime(args: Args) -> Result<()> {
    let required_bdfs = load_required_bdfs(&args)?;
    let matrix_path = args
        .matrix_envelope
        .as_deref()
        .context("runtime phase requires --matrix-envelope")?;
    let verified = matrix::verify_envelope(matrix_path, &args.trusted_key_dir)?;
    matrix::check_and_persist_generation(&verified, &args.matrix_state)?;

    let host_bytes = fs::read(&args.host_snapshot).with_context(|| {
        format!(
            "read host preflight snapshot {}",
            args.host_snapshot.display()
        )
    })?;
    let host: serde_json::Value =
        serde_json::from_slice(&host_bytes).context("parse host preflight snapshot")?;
    let host_matrix = host
        .get("support_matrix")
        .context("host preflight snapshot has no support_matrix metadata")?;
    if host_matrix
        .get("signature_valid")
        .and_then(serde_json::Value::as_bool)
        != Some(true)
        || host_matrix
            .get("sha256")
            .and_then(serde_json::Value::as_str)
            != Some(verified.sha256.as_str())
    {
        bail!("host preflight snapshot does not reference the currently verified support-matrix digest");
    }

    let client = vpp_api::VppApiClient::new(
        &args.vpp_api_bridge,
        &args.vpp_api_socket,
        std::time::Duration::from_secs(args.api_timeout_seconds.max(1)),
    );
    let runtime = client
        .dump_hardware()
        .context("collect VPP-owned DPDK runtime inventory")?;
    let final_snapshot = reconcile::reconcile(
        &host,
        &runtime,
        verified.payload.as_ref(),
        verified.signature_valid,
        &required_bdfs,
    )?;

    let schema_bytes = fs::read(&args.schema)
        .with_context(|| format!("read hwcaps schema {}", args.schema.display()))?;
    let schema: serde_json::Value =
        serde_json::from_slice(&schema_bytes).context("parse hwcaps JSON Schema")?;
    snapshot::validate_snapshot(&schema, &final_snapshot)?;
    snapshot::write_atomic(&args.runtime_output, &final_snapshot)?;
    println!("{}", serde_json::to_string_pretty(&final_snapshot)?);

    if final_snapshot
        .get("admission")
        .and_then(|v| v.get("decision"))
        .and_then(serde_json::Value::as_str)
        != Some("allow")
    {
        bail!("forwarding admission denied; final hardware snapshot was written for diagnostics");
    }
    Ok(())
}

fn load_required_bdfs(args: &Args) -> Result<Vec<String>> {
    let mut values = args.required_bdf.clone();
    if let Some(path) = args.required_bdf_file.as_deref() {
        let content = fs::read_to_string(path)
            .with_context(|| format!("read required forwarding BDF file {}", path.display()))?;
        for line in content.lines() {
            let value = line.split('#').next().unwrap_or("").trim();
            if !value.is_empty() {
                values.push(value.to_owned());
            }
        }
    }
    if values.is_empty() {
        bail!("an explicit non-empty forwarding BDF allow-list is required");
    }
    let mut unique = std::collections::BTreeSet::new();
    for value in values {
        let normalized = value.to_ascii_lowercase();
        if !valid_pci_bdf(&normalized) {
            bail!("invalid PCI BDF in forwarding allow-list: {value}");
        }
        if !unique.insert(normalized.clone()) {
            bail!("duplicate PCI BDF in forwarding allow-list: {normalized}");
        }
    }
    Ok(unique.into_iter().collect())
}

fn valid_pci_bdf(value: &str) -> bool {
    let Some((domain, rest)) = value.split_once(':') else {
        return false;
    };
    let Some((bus, rest)) = rest.split_once(':') else {
        return false;
    };
    let Some((device, function)) = rest.split_once('.') else {
        return false;
    };
    if domain.len() != 4
        || bus.len() != 2
        || device.len() != 2
        || function.len() != 1
        || !domain.bytes().all(|b| b.is_ascii_hexdigit())
        || !bus.bytes().all(|b| b.is_ascii_hexdigit())
        || !device.bytes().all(|b| b.is_ascii_hexdigit())
        || !function.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return false;
    }
    let Ok(device_id) = u8::from_str_radix(device, 16) else {
        return false;
    };
    let Ok(function_id) = u8::from_str_radix(function, 16) else {
        return false;
    };
    device_id <= 0x1f && function_id <= 7
}

fn run_admission_check(args: Args) -> Result<()> {
    let required = load_required_bdfs(&args)?;
    let metadata = fs::symlink_metadata(&args.runtime_snapshot).with_context(|| {
        format!(
            "inspect runtime admission snapshot {}",
            args.runtime_snapshot.display()
        )
    })?;
    if !metadata.file_type().is_file() {
        bail!("runtime admission snapshot must be a regular file, not a symlink or special file");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.uid() != 0 || metadata.mode() & 0o022 != 0 {
            bail!("runtime admission snapshot must be root-owned and not group/world writable");
        }
    }

    let bytes = fs::read(&args.runtime_snapshot).with_context(|| {
        format!(
            "read runtime admission snapshot {}",
            args.runtime_snapshot.display()
        )
    })?;
    let snapshot: serde_json::Value =
        serde_json::from_slice(&bytes).context("parse runtime admission snapshot")?;
    let schema_bytes = fs::read(&args.schema)
        .with_context(|| format!("read hwcaps schema {}", args.schema.display()))?;
    let schema: serde_json::Value =
        serde_json::from_slice(&schema_bytes).context("parse hwcaps JSON Schema")?;
    snapshot::validate_snapshot(&schema, &snapshot)?;

    if snapshot
        .get("support_status")
        .and_then(serde_json::Value::as_str)
        != Some("supported")
        || snapshot
            .pointer("/admission/decision")
            .and_then(serde_json::Value::as_str)
            != Some("allow")
        || snapshot
            .pointer("/admission/matrix_signature_valid")
            .and_then(serde_json::Value::as_bool)
            != Some(true)
        || snapshot
            .pointer("/support_matrix/signature_valid")
            .and_then(serde_json::Value::as_bool)
            != Some(true)
    {
        bail!("forwarding admission denied: snapshot is not fully supported by a verified matrix");
    }

    let allowed = snapshot
        .pointer("/admission/allowed_bdfs")
        .and_then(serde_json::Value::as_array)
        .context("admission snapshot has no allowed_bdfs")?;
    let required_in_snapshot = snapshot
        .pointer("/admission/required_bdfs")
        .and_then(serde_json::Value::as_array)
        .context("admission snapshot has no required_bdfs")?;
    let to_set = |values: &[serde_json::Value]| -> Result<std::collections::BTreeSet<String>> {
        values
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_ascii_lowercase)
                    .context("BDF allow-list contains a non-string value")
            })
            .collect()
    };
    let expected: std::collections::BTreeSet<String> = required.into_iter().collect();
    if to_set(allowed)? != expected || to_set(required_in_snapshot)? != expected {
        bail!(
            "forwarding admission BDF allow-list does not exactly match configured required BDFs"
        );
    }

    let generated_at = snapshot
        .get("generated_at")
        .and_then(serde_json::Value::as_str)
        .context("runtime snapshot has no generated_at timestamp")?;
    let generated_at = chrono::DateTime::parse_from_rfc3339(generated_at)
        .context("runtime snapshot generated_at is not RFC3339")?;
    let age = chrono::Utc::now().signed_duration_since(generated_at.with_timezone(&chrono::Utc));
    let max_age = args.max_snapshot_age_seconds.min(i64::MAX as u64) as i64;
    if age.num_seconds() < -5 || age.num_seconds() > max_age {
        bail!("runtime admission snapshot is stale or has a future timestamp");
    }

    let nics = snapshot
        .get("nic_capabilities")
        .and_then(serde_json::Value::as_array)
        .context("runtime snapshot has no NIC capability array")?;
    for bdf in &expected {
        let nic = nics
            .iter()
            .find(|nic| {
                nic.get("pci_bdf")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|value| value.eq_ignore_ascii_case(bdf))
            })
            .with_context(|| format!("required BDF {bdf} missing from final NIC inventory"))?;
        let status = nic
            .get("support_status")
            .and_then(serde_json::Value::as_str);
        if !matches!(status, Some("supported" | "supported_with_limits"))
            || nic
                .pointer("/runtime/observed")
                .and_then(serde_json::Value::as_bool)
                != Some(true)
        {
            bail!("required BDF {bdf} is not runtime-qualified");
        }
    }

    println!(
        "forwarding admission verified for {} exact PCI BDF(s)",
        expected.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_canonical_pci_bdfs() {
        assert!(valid_pci_bdf("0000:3b:00.0"));
        assert!(valid_pci_bdf("ffff:ff:1f.7"));
        assert!(!valid_pci_bdf("0000:3b:20.0"));
        assert!(!valid_pci_bdf("0000:3b:00.8"));
        assert!(!valid_pci_bdf("3b:00.0"));
        assert!(!valid_pci_bdf("0000:3b:00"));
        assert!(!valid_pci_bdf("0000:3b:00.0/"));
    }
}
