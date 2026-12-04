use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// Rust-owned VPP inventory client. The small C bridge contains only the
/// release-generated VAPI transport bindings; policy and reconciliation stay in Rust.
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
        let stdout_reader = thread::spawn(move || {
            let mut bytes = Vec::new();
            let result = stdout.read_to_end(&mut bytes);
            (result, bytes)
        });
        let stderr_reader = thread::spawn(move || {
            let mut bytes = Vec::new();
            let result = stderr.read_to_end(&mut bytes);
            (result, bytes)
        });

        let deadline = Instant::now() + self.timeout;
        let status = loop {
            if let Some(status) = child.try_wait().context("poll VPP API bridge")? {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                let (_, error_bytes) = stderr_reader.join().unwrap_or_else(|_| (Ok(0), Vec::new()));
                let detail = String::from_utf8_lossy(&error_bytes);
                bail!(
                    "VPP binary API request timed out after {:?}: {}",
                    self.timeout,
                    detail.trim()
                );
            }
            thread::sleep(Duration::from_millis(20));
        };

        let (stdout_result, stdout_bytes) = stdout_reader
            .join()
            .map_err(|_| anyhow::anyhow!("VPP bridge stdout reader panicked"))?;
        let (stderr_result, stderr_bytes) = stderr_reader
            .join()
            .map_err(|_| anyhow::anyhow!("VPP bridge stderr reader panicked"))?;
        stdout_result.context("read VPP bridge stdout")?;
        stderr_result.context("read VPP bridge stderr")?;
        if !status.success() {
            bail!(
                "VPP binary API bridge exited with {}: {}",
                status,
                String::from_utf8_lossy(&stderr_bytes).trim()
            );
        }

        let runtime: Value = serde_json::from_slice(&stdout_bytes)
            .context("parse VPP binary API runtime inventory JSON")?;
        if runtime.get("schema_version").and_then(Value::as_str) != Some("vrouter.hwcap.runtime/v1")
        {
            bail!("VPP bridge returned an unsupported runtime inventory schema");
        }
        if runtime
            .get("kernel_release")
            .and_then(Value::as_str)
            .is_none()
            || runtime.get("vpp_version").and_then(Value::as_str).is_none()
            || runtime.get("ports").and_then(Value::as_array).is_none()
        {
            bail!("VPP bridge returned an incomplete runtime inventory");
        }
        Ok(runtime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_bridge_before_connecting() {
        let client = VppApiClient::new(
            "/definitely/not/a/vpp-bridge",
            "/run/vpp/api.sock",
            Duration::from_secs(1),
        );
        assert!(client.dump_hardware().is_err());
    }
}
