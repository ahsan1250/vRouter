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
    if args.required_bdf.is_empty() {
        bail!("runtime phase requires one or more explicit --required-bdf values; forwarding admission is fail-closed");
    }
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
        &args.required_bdf,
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
