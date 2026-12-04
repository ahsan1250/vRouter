use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const MAX_RUNTIME_JSON_BYTES: u64 = 1024 * 1024;
const MAX_BRIDGE_STDERR_BYTES: u64 = 64 * 1024;
const RUNTIME_SCHEMA: &str = "vrouter.hwcap.runtime/v1";

/// Rust-owned VPP inventory client. The C bridge contains only release-generated
/// VAPI transport bindings; policy and reconciliation remain in Rust.
pub struct VppApiClient {
    bridge: PathBuf,
    socket: PathBuf,
    timeout: Duration,
}

impl VppApiClient {
    pub fn new(bridge: impl Into<PathBuf>, socket: impl Into<PathBuf>, timeout: Duration) -> Self {
        Self {
            bridge: bridge.into(),
            socket: socket.into(),
            timeout,
        }
    }

    pub fn dump_hardware(&self) -> Result<Value> {
        if !self.bridge.is_file() {
            bail!(
                "VPP API bridge executable is missing: {}",
                self.bridge.display()
            );
        }
        if !Path::new(&self.socket).exists() {
            bail!("VPP API socket is unavailable: {}", self.socket.display());
        }

        let mut child = Command::new(&self.bridge)
            .arg("--socket")
            .arg(&self.socket)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("start VPP API bridge {}", self.bridge.display()))?;

        let mut stdout = child.stdout.take().context("capture VPP bridge stdout")?;
        let mut stderr = child.stderr.take().context("capture VPP bridge stderr")?;
        // Bound both pipes: a faulty or compromised bridge must not exhaust the
        // control-plane process by emitting unbounded data.
        let stdout_reader =
            thread::spawn(move || read_limited(&mut stdout, MAX_RUNTIME_JSON_BYTES));
        let stderr_reader =
            thread::spawn(move || read_limited(&mut stderr, MAX_BRIDGE_STDERR_BYTES));

        let deadline = Instant::now() + self.timeout.max(Duration::from_millis(1));
        let status = loop {
            if let Some(status) = child.try_wait().context("poll VPP API bridge")? {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_reader.join();
                let (_, error_bytes, _) = stderr_reader
                    .join()
                    .unwrap_or_else(|_| (Ok(0), Vec::new(), false));
                bail!(
                    "VPP binary API request timed out after {:?}: {}",
                    self.timeout,
                    String::from_utf8_lossy(&error_bytes).trim()
                );
            }
            thread::sleep(Duration::from_millis(20));
        };

        let (stdout_result, stdout_bytes, stdout_truncated) = stdout_reader
            .join()
            .map_err(|_| anyhow::anyhow!("VPP bridge stdout reader panicked"))?;
        let (stderr_result, stderr_bytes, _) = stderr_reader
            .join()
            .map_err(|_| anyhow::anyhow!("VPP bridge stderr reader panicked"))?;
        stdout_result.context("read VPP bridge stdout")?;
        stderr_result.context("read VPP bridge stderr")?;
        if stdout_truncated {
            bail!(
                "VPP bridge runtime inventory exceeds the {} byte limit",
                MAX_RUNTIME_JSON_BYTES
            );
        }
        if !status.success() {
            bail!(
                "VPP binary API bridge exited with {}: {}",
                status,
                String::from_utf8_lossy(&stderr_bytes).trim()
            );
        }

        let runtime: Value = serde_json::from_slice(&stdout_bytes)
            .context("parse VPP binary API runtime inventory JSON")?;
        validate_runtime_inventory(&runtime)?;
        Ok(runtime)
    }
}

/// Read at most limit + 1 bytes so callers can detect oversized output without
/// allocating memory proportional to an untrusted child process' output.
fn read_limited(reader: &mut impl Read, limit: u64) -> (std::io::Result<usize>, Vec<u8>, bool) {
    let mut bytes = Vec::new();
    let result = reader.take(limit + 1).read_to_end(&mut bytes);
    let truncated = bytes.len() as u64 > limit;
    if truncated {
        bytes.truncate(limit as usize);
    }
    (result, bytes, truncated)
}

fn validate_runtime_inventory(runtime: &Value) -> Result<()> {
    if runtime.get("schema_version").and_then(Value::as_str) != Some(RUNTIME_SCHEMA) {
        bail!("VPP bridge returned an unsupported runtime inventory schema");
    }
    for field in ["kernel_release", "vpp_version"] {
        if runtime
            .get(field)
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            bail!("VPP bridge returned an empty or missing {field}");
        }
    }
    let ports = runtime
        .get("ports")
        .and_then(Value::as_array)
        .context("VPP bridge returned no ports array")?;
    let mut port_ids = std::collections::BTreeSet::new();
    let mut bdfs = std::collections::BTreeSet::new();
    for port in ports {
        let id = port
            .get("port_id")
            .and_then(Value::as_u64)
            .context("VPP runtime port has no valid port_id")?;
        if !port_ids.insert(id) {
            bail!("VPP runtime inventory contains duplicate DPDK port_id {id}");
        }
        if port.get("pci_bdf_known").and_then(Value::as_bool) == Some(true) {
            let bdf = port
                .get("pci_bdf")
                .and_then(Value::as_str)
                .context("VPP runtime marks PCI BDF known but omits pci_bdf")?;
            if !valid_pci_bdf(bdf) {
                bail!("VPP runtime reports a non-canonical PCI BDF: {bdf}");
            }
            if !bdfs.insert(bdf.to_ascii_lowercase()) {
                bail!("VPP runtime inventory contains duplicate PCI BDF {bdf}");
            }
        }
    }
    Ok(())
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
    domain.len() == 4
        && bus.len() == 2
        && device.len() == 2
        && function.len() == 1
        && domain.bytes().all(|b| b.is_ascii_hexdigit())
        && bus.bytes().all(|b| b.is_ascii_hexdigit())
        && device.bytes().all(|b| b.is_ascii_hexdigit())
        && function.bytes().all(|b| b.is_ascii_hexdigit())
        && u8::from_str_radix(device, 16).is_ok_and(|v| v <= 0x1f)
        && u8::from_str_radix(function, 16).is_ok_and(|v| v <= 7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_missing_bridge_before_connecting() {
        let client = VppApiClient::new(
            "/definitely/not/a/vpp-bridge",
            "/run/vpp/api.sock",
            Duration::from_secs(1),
        );
        assert!(client.dump_hardware().is_err());
    }

    #[test]
    fn validates_runtime_identity_and_unique_ports() {
        let valid = json!({
            "schema_version": RUNTIME_SCHEMA,
            "kernel_release": "6.8.0",
            "vpp_version": "26.10",
            "ports": [{
                "port_id": 0,
                "pci_bdf_known": true,
                "pci_bdf": "0000:3b:00.0"
            }]
        });
        assert!(validate_runtime_inventory(&valid).is_ok());

        let mut duplicate = valid.clone();
        duplicate["ports"]
            .as_array_mut()
            .unwrap()
            .push(valid["ports"][0].clone());
        assert!(validate_runtime_inventory(&duplicate).is_err());

        let mut malformed = valid;
        malformed["ports"][0]["pci_bdf"] = json!("representor-3");
        assert!(validate_runtime_inventory(&malformed).is_err());
    }

    #[test]
    fn bounded_reader_detects_oversized_child_output() {
        let mut input = &b"12345"[..];
        let (result, bytes, truncated) = read_limited(&mut input, 4);
        assert!(result.is_ok());
        assert_eq!(bytes, b"1234");
        assert!(truncated);
    }
}
