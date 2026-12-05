//! Read-only command execution boundary used by optional collectors.

use std::path::PathBuf;
use std::process::Command;

/// Default absolute path to the ethtool binary.
pub const DEFAULT_ETHTOOL_PATH: &str = "/usr/sbin/ethtool";
/// Default absolute path to the devlink binary.
pub const DEFAULT_DEVLINK_PATH: &str = "/usr/sbin/devlink";

/// Captured output from a read-only command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    /// Whether the command exited successfully.
    pub success: bool,
    /// Standard output.
    pub stdout: String,
    /// Standard error.
    pub stderr: String,
}

/// Command execution failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CommandError {
    /// The executable is not installed.
    #[error("command {program} not found")]
    NotFound {
        /// Program name.
        program: String,
    },
    /// The executable could not be started.
    #[error("command {program} failed: {message}")]
    Io {
        /// Program name.
        program: String,
        /// Operating-system error.
        message: String,
    },
}

/// Read-only command runner. Implementations must never invoke a shell.
pub trait CommandRunner {
    /// Runs a program with an argument array.
    fn output(&self, program: &str, args: &[&str]) -> Result<CommandOutput, CommandError>;
}

/// Host command runner using `std::process::Command` and an argument array.
#[derive(Debug, Clone)]
pub struct SystemCommandRunner {
    ethtool_path: PathBuf,
    devlink_path: PathBuf,
}

impl Default for SystemCommandRunner {
    fn default() -> Self {
        Self::new(DEFAULT_ETHTOOL_PATH, DEFAULT_DEVLINK_PATH)
    }
}

impl SystemCommandRunner {
    /// Creates a runner with explicit absolute binary paths.
    #[must_use]
    pub fn new(ethtool_path: impl Into<PathBuf>, devlink_path: impl Into<PathBuf>) -> Self {
        Self {
            ethtool_path: ethtool_path.into(),
            devlink_path: devlink_path.into(),
        }
    }

    fn program_path(&self, program: &str) -> PathBuf {
        match program {
            "ethtool" => self.ethtool_path.clone(),
            "devlink" => self.devlink_path.clone(),
            other => PathBuf::from(other),
        }
    }
}

impl CommandRunner for SystemCommandRunner {
    fn output(&self, program: &str, args: &[&str]) -> Result<CommandOutput, CommandError> {
        let path = self.program_path(program);
        let display = path.display().to_string();
        let output = Command::new(path)
            .args(args)
            .env_clear()
            .env("LC_ALL", "C")
            .output()
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::NotFound => CommandError::NotFound { program: display },
                _ => CommandError::Io {
                    program: display,
                    message: error.to_string(),
                },
            })?;
        Ok(CommandOutput {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::{CommandRunner, SystemCommandRunner};

    #[test]
    fn system_runner_uses_configured_absolute_path() {
        let directory = tempfile::tempdir().expect("tempdir");
        let program = directory.path().join("fake-ethtool");
        std::fs::write(&program, "#!/bin/sh\nprintf 'FAKE_ETHTOOL %s\\n' \"$*\"\n")
            .expect("script");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
            .expect("executable");

        let runner = SystemCommandRunner::new(&program, &program);
        let output = runner
            .output("ethtool", &["-i", "eth0"])
            .expect("run fake program");
        assert!(output.success);
        assert_eq!(output.stdout.trim(), "FAKE_ETHTOOL -i eth0");
    }

    #[test]
    fn system_runner_clears_environment_and_sets_c_locale() {
        let runner = SystemCommandRunner::new("/usr/bin/env", "/usr/bin/env");
        let output = runner.output("ethtool", &[]).expect("run env");
        assert!(output.success);
        assert_eq!(output.stdout.trim(), "LC_ALL=C");
    }
}
