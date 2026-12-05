//! Configuration errors mapped to the registered error-code registry.

use vrouter_common::{error_codes, ErrorCode, Generation};
use vrouter_dp::DpError;

/// Configuration error with a registered code.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// Schema validation failed.
    #[error("schema validation failed: {0}")]
    Schema(String),
    /// Semantic validation failed.
    #[error("semantic validation failed: {0}")]
    Semantic(String),
    /// A referenced object is missing.
    #[error("referenced object missing: {0}")]
    MissingReference(String),
    /// Candidate generation does not match the base.
    #[error("candidate generation mismatch: expected {expected}, got {actual}")]
    GenerationMismatch {
        /// Current candidate generation.
        expected: Generation,
        /// Caller-supplied base generation.
        actual: Generation,
    },
    /// Commit failed and the previous state was restored where possible.
    #[error("commit failed: {0}")]
    CommitFailed(String),
    /// Dataplane dry-run rejected the candidate.
    #[error("dataplane dry-run rejected the candidate: {0}")]
    DryRunRejected(String),
    /// No rollback target exists.
    #[error("rollback target not found")]
    RollbackTargetNotFound,
    /// The configuration is locked by another commit.
    #[error("configuration locked by another commit")]
    Locked,
    /// Operation is invalid in the current state.
    #[error("invalid commit state: {0}")]
    InvalidState(String),
    /// Storage failed.
    #[error("configuration storage failed: {0}")]
    Storage(String),
}

impl ConfigError {
    /// Returns the registered error code.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::Schema(_) => error_codes::VR_CFG_2001,
            Self::Semantic(_) => error_codes::VR_CFG_2002,
            Self::MissingReference(_) => error_codes::VR_CFG_2003,
            Self::GenerationMismatch { .. } => error_codes::VR_CFG_2004,
            Self::CommitFailed(_) | Self::Storage(_) | Self::InvalidState(_) => {
                error_codes::VR_CFG_2005
            }
            Self::DryRunRejected(_) => error_codes::VR_CFG_2006,
            Self::RollbackTargetNotFound => error_codes::VR_CFG_2007,
            Self::Locked => error_codes::VR_CFG_2008,
        }
    }
}

impl From<DpError> for ConfigError {
    fn from(error: DpError) -> Self {
        match error {
            DpError::StageRejected(message) | DpError::Unsupported(message) => {
                Self::DryRunRejected(message)
            }
            other => Self::CommitFailed(other.to_string()),
        }
    }
}
