//! Read-only command execution boundary used by optional collectors.

use std::process::Command;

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
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemCommandRunner;

impl CommandRunner for SystemCommandRunner {
    fn output(&self, program: &str, args: &[&str]) -> Result<CommandOutput, CommandError> {
        let output =
            Command::new(program)
                .args(args)
                .output()
                .map_err(|error| match error.kind() {
                    std::io::ErrorKind::NotFound => CommandError::NotFound {
                        program: program.to_owned(),
                    },
                    _ => CommandError::Io {
                        program: program.to_owned(),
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
