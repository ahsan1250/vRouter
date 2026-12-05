//! Shared identifiers, registered error codes, time helpers and tracing setup.

pub mod error_codes;
pub mod ids;
pub mod time;
pub mod tracing;

pub use error_codes::ErrorCode;
pub use ids::{Generation, InterfaceId, PciBdf, SessionId, VrfId};

use std::fmt;

/// Error carrying a registered [`ErrorCode`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VrouterError {
    code: ErrorCode,
    message: String,
    retryable: bool,
}

impl VrouterError {
    /// Creates an error with an explicit retryability flag.
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            message: message.into(),
            retryable,
        }
    }

    /// Returns the registered code.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        self.code
    }

    /// Returns the operator-facing message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns whether a client may retry with backoff.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        self.retryable
    }
}

impl fmt::Display for VrouterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for VrouterError {}

/// Crate result alias.
pub type Result<T> = std::result::Result<T, VrouterError>;
