mod discovery;
mod matrix;
mod snapshot;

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
        Phase::Runtime => bail!("runtime phase requires the VPP binary API client; host-only build does not claim runtime qualification"),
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
