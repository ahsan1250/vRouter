//! Read-only hardware probe CLI.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use tempfile::NamedTempFile;
use time::OffsetDateTime;
use vrouter_hwprobe::{
    build_snapshot, load_signed_matrix_with_options, publish_snapshot, validate_snapshot,
    HwcapsSnapshot, MatrixError, MatrixLoadOptions, Probe, RootedFs, SupportStatus,
    SystemCommandRunner, TrustStore, DEFAULT_DEVLINK_PATH, DEFAULT_ETHTOOL_PATH,
};

/// Exit code for successful probe execution.
const EXIT_OK: u8 = 0;
/// Exit code for command-line usage errors.
const EXIT_USAGE: u8 = 2;
/// Exit code for an invalid, expired, replayed or duplicate matrix.
const EXIT_MATRIX: u8 = 3;
/// Exit code for inventory or output failure.
const EXIT_PROBE: u8 = 4;

#[derive(Debug, Parser)]
#[command(
    name = "vrouter-hwprobe",
    version,
    about = "Read-only host hardware probe with signed support-matrix admission"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Discover hardware and publish a fail-closed admission snapshot.
    Probe(ProbeArgs),
}

#[derive(Debug, Args)]
struct ProbeArgs {
    /// Filesystem root containing sysfs and procfs.
    #[arg(long, default_value = "/")]
    sysfs_root: PathBuf,
    /// Signed support-matrix YAML.
    #[arg(long)]
    matrix: Option<PathBuf>,
    /// Hex-encoded Ed25519 signature over the exact matrix bytes.
    #[arg(long)]
    signature: Option<PathBuf>,
    /// Directory of trusted public keys; file stem is the key ID.
    #[arg(long)]
    trust_keys: Option<PathBuf>,
    /// Enrich links with read-only rtnetlink discovery.
    #[arg(long)]
    netlink: bool,
    /// Absolute path to the read-only ethtool binary.
    #[arg(long, default_value = DEFAULT_ETHTOOL_PATH)]
    ethtool_path: PathBuf,
    /// Absolute path to the read-only devlink binary.
    #[arg(long, default_value = DEFAULT_DEVLINK_PATH)]
    devlink_path: PathBuf,
    /// Atomic output path; stdout when omitted.
    #[arg(long)]
    output: Option<PathBuf>,
    /// Output format.
    #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
    format: OutputFormat,
    /// Persisted last-accepted matrix sequence.
    #[arg(long, default_value = "/var/lib/vrouter/hwprobe/matrix-sequence")]
    state_file: PathBuf,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    /// Canonical hwcaps JSON snapshot.
    Json,
    /// Human-readable NIC summary.
    Text,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Probe(args) => run_probe(args),
    }
}

fn run_probe(args: ProbeArgs) -> ExitCode {
    if args.matrix.is_some() != args.signature.is_some() {
        eprintln!("--matrix and --signature must be provided together");
        return ExitCode::from(EXIT_USAGE);
    }
    if args.trust_keys.is_some() && args.matrix.is_none() {
        eprintln!("--trust-keys requires --matrix and --signature");
        return ExitCode::from(EXIT_USAGE);
    }

    let (matrix, matrix_error) = load_matrix(&args);
    let fs = RootedFs::new(&args.sysfs_root);
    let runner = SystemCommandRunner::new(args.ethtool_path.clone(), args.devlink_path.clone());
    let probe = if args.netlink {
        Probe::with_netlink_and_collectors(&fs, &runner)
    } else {
        Probe::with_collectors(&fs, &runner)
    };
    let inventory = match probe.inventory() {
        Ok(inventory) => inventory,
        Err(error) => {
            eprintln!("{}: {error}", error.code());
            return ExitCode::from(EXIT_PROBE);
        }
    };
    let built = build_snapshot(
        &inventory,
        matrix.as_ref(),
        matrix_error.as_ref(),
        vrouter_common::time::now_rfc3339(),
        1,
    );
    let output = match args.format {
        OutputFormat::Json => render_json(&built.snapshot),
        OutputFormat::Text => render_text(&built.snapshot),
    };
    let output = match output {
        Ok(output) => output,
        Err(error) => {
            eprintln!("snapshot rendering failed: {error}");
            return ExitCode::from(EXIT_PROBE);
        }
    };
    if let Err(error) = write_output(&args, &output) {
        eprintln!("snapshot output failed: {error}");
        return ExitCode::from(EXIT_PROBE);
    }
    if let Some(error) = matrix_error {
        eprintln!("{}: {error}", error.code());
        return ExitCode::from(EXIT_MATRIX);
    }
    ExitCode::from(EXIT_OK)
}

fn load_matrix(args: &ProbeArgs) -> (Option<vrouter_hwprobe::SignedMatrix>, Option<MatrixError>) {
    let (Some(matrix_path), Some(signature_path)) = (&args.matrix, &args.signature) else {
        return (None, None);
    };
    let Some(trust_path) = &args.trust_keys else {
        return (None, None);
    };
    let trust = match load_trust_store(trust_path) {
        Ok(trust) => trust,
        Err(error) => return (None, Some(error)),
    };
    let bytes = match std::fs::read(matrix_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return (
                None,
                Some(MatrixError::Yaml(format!(
                    "{}: {error}",
                    matrix_path.display()
                ))),
            )
        }
    };
    let signature = match std::fs::read_to_string(signature_path) {
        Ok(signature) => signature,
        Err(error) => {
            return (
                None,
                Some(MatrixError::KeyEncoding(format!(
                    "{}: {error}",
                    signature_path.display()
                ))),
            )
        }
    };
    let options = MatrixLoadOptions {
        now: OffsetDateTime::now_utc(),
        state_path: Some(&args.state_file),
    };
    match load_signed_matrix_with_options(&bytes, signature.trim(), &trust, options) {
        Ok(matrix) => (Some(matrix), None),
        Err(error) => (None, Some(error)),
    }
}

fn load_trust_store(path: &Path) -> Result<TrustStore, MatrixError> {
    let mut entries = std::fs::read_dir(path)
        .map_err(|error| MatrixError::KeyEncoding(format!("{}: {error}", path.display())))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| MatrixError::KeyEncoding(format!("{}: {error}", path.display())))?;
    entries.sort_by_key(std::fs::DirEntry::file_name);
    let mut trust = TrustStore::new();
    let mut count = 0_usize;
    for entry in entries {
        if !entry
            .file_type()
            .map(|kind| kind.is_file())
            .unwrap_or(false)
        {
            continue;
        }
        let Some(key_id) = entry.file_name().to_str().map(ToOwned::to_owned) else {
            continue;
        };
        let key = std::fs::read_to_string(entry.path()).map_err(|error| {
            MatrixError::KeyEncoding(format!("{}: {error}", entry.path().display()))
        })?;
        trust.insert_hex(key_id, key.trim())?;
        count += 1;
    }
    if count == 0 {
        return Err(MatrixError::KeyEncoding(format!(
            "{}: no trusted public keys",
            path.display()
        )));
    }
    Ok(trust)
}

fn render_json(snapshot: &HwcapsSnapshot) -> Result<String, String> {
    validate_snapshot(snapshot).map_err(|error| error.to_string())?;
    serde_json::to_string_pretty(snapshot).map_err(|error| error.to_string())
}

fn render_text(snapshot: &HwcapsSnapshot) -> Result<String, String> {
    let mut out = String::new();
    out.push_str("vrouter-hwprobe snapshot\n");
    out.push_str(&format!("generated_at: {}\n", snapshot.generated_at));
    out.push_str(&format!(
        "support_status: {}\n",
        status_name(snapshot.support_status)
    ));
    out.push_str(&format!(
        "admission: {}\n",
        if snapshot.admission.held {
            "HELD"
        } else {
            "ALLOWED"
        }
    ));
    for reason in &snapshot.admission.reasons {
        out.push_str(&format!("admission_reason: {reason}\n"));
    }
    for reason in &snapshot.support_reasons {
        out.push_str(&format!("support_reason: {reason}\n"));
    }
    for error in &snapshot.discovery_errors {
        out.push_str(&format!("discovery_error: {error}\n"));
    }
    for nic in &snapshot.nic_capabilities {
        out.push_str(&format!("NIC {}\n", nic.pci_bdf));
        out.push_str(&format!(
            "  identity: {}:{} [{}:{}]\n",
            nic.pci_vendor_id.as_deref().unwrap_or("unknown"),
            nic.pci_device_id.as_deref().unwrap_or("unknown"),
            nic.pci_subsystem_vendor_id.as_deref().unwrap_or("unknown"),
            nic.pci_subsystem_device_id.as_deref().unwrap_or("unknown")
        ));
        out.push_str(&format!(
            "  driver: {}\n",
            nic.kernel_driver.as_deref().unwrap_or("unknown")
        ));
        out.push_str(&format!(
            "  pcie: gen {} x{}\n",
            nic.pcie_negotiated_generation
                .map_or_else(|| "unknown".to_owned(), |value| value.to_string()),
            nic.pcie_negotiated_lanes
                .map_or_else(|| "unknown".to_owned(), |value| value.to_string())
        ));
        out.push_str(&format!(
            "  numa_node: {}\n",
            nic.numa_node
                .map_or_else(|| "unknown".to_owned(), |value| value.to_string())
        ));
        let speed = nic
            .ports
            .iter()
            .find_map(|port| port.current_speed_gbps)
            .or_else(|| nic.negotiated_port_speeds_gbps.first().copied())
            .map_or_else(|| "unknown".to_owned(), |value| format!("{value} Gbps"));
        out.push_str(&format!("  link_speed: {speed}\n"));
        out.push_str(&format!("  status: {}\n", status_name(nic.support_status)));
        for reason in &nic.support_reasons {
            out.push_str(&format!("  reason: {reason}\n"));
        }
    }
    Ok(out)
}

fn write_output(args: &ProbeArgs, output: &str) -> Result<(), String> {
    match &args.output {
        Some(path) if matches!(args.format, OutputFormat::Json) => {
            let snapshot: HwcapsSnapshot =
                serde_json::from_str(output).map_err(|error| error.to_string())?;
            publish_snapshot(&snapshot, path).map_err(|error| error.to_string())
        }
        Some(path) => write_atomic(path, output.as_bytes()).map_err(|error| error.to_string()),
        None => {
            print!("{output}");
            if !output.ends_with('\n') {
                println!();
            }
            Ok(())
        }
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let mut temp = NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist(path).map_err(|error| error.error)?;
    if let Ok(directory) = std::fs::File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}

fn status_name(status: SupportStatus) -> &'static str {
    match status {
        SupportStatus::Supported => "supported",
        SupportStatus::SupportedWithLimits => "supported_with_limits",
        SupportStatus::Candidate => "candidate",
        SupportStatus::Unvalidated => "unvalidated",
        SupportStatus::Unsupported => "unsupported",
    }
}
