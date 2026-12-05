//! Dataplane programming boundary.
//!
//! This crate intentionally contains no VPP binary API client. It defines the trait that the
//! configuration engine uses and an in-memory fake for tests.

use std::cell::RefCell;
use std::fmt;

use vrouter_common::{error_codes, ErrorCode, Generation};

/// Desired dataplane state for one configuration generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesiredState {
    /// Configuration generation.
    pub generation: Generation,
    /// Serialized candidate configuration.
    pub config_json: String,
}

/// Opaque token returned by a successful stage operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageToken {
    /// Generation being staged.
    pub generation: Generation,
    /// Fake/implementation-specific token number.
    pub token: u64,
}

/// Dataplane programming failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DpError {
    /// The dataplane rejected the staged object set.
    #[error("dataplane stage rejected: {0}")]
    StageRejected(String),
    /// The dataplane failed to apply a staged generation.
    #[error("dataplane apply failed: {0}")]
    ApplyFailed(String),
    /// The dataplane failed to abort a staged generation.
    #[error("dataplane abort failed: {0}")]
    AbortFailed(String),
    /// The requested generation is stale.
    #[error("stale dataplane generation {requested}; current is {current}")]
    StaleGeneration {
        /// Requested generation.
        requested: Generation,
        /// Current generation.
        current: Generation,
    },
    /// The dataplane does not support an object.
    #[error("dataplane object unsupported: {0}")]
    Unsupported(String),
}

impl DpError {
    /// Returns the registered error code for this failure.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::StageRejected(_) | Self::Unsupported(_) => error_codes::VR_DP_1303,
            Self::ApplyFailed(_) | Self::AbortFailed(_) => error_codes::VR_DP_1302,
            Self::StaleGeneration { .. } => error_codes::VR_DP_1301,
        }
    }
}

/// Transactional dataplane programming interface.
pub trait DataplaneClient {
    /// Runs a side-effect-free dataplane validation of the desired state.
    fn dry_run(&self, state: &DesiredState) -> Result<(), DpError>;

    /// Stages a generation without applying it.
    fn stage(&self, state: &DesiredState) -> Result<StageToken, DpError>;

    /// Applies a previously staged generation.
    fn apply(&self, token: StageToken) -> Result<(), DpError>;

    /// Aborts a previously staged generation.
    fn abort(&self, token: StageToken) -> Result<(), DpError>;
}

#[derive(Debug, Default)]
struct FakeState {
    next_token: u64,
    staged: Vec<StageToken>,
    applied: Option<Generation>,
    aborted: Vec<StageToken>,
    fail_dry_run: bool,
    fail_stage: bool,
    fail_apply: bool,
    fail_abort: bool,
}

/// In-memory dataplane fake for unit tests.
#[derive(Debug, Default)]
pub struct InMemoryDataplane {
    state: RefCell<FakeState>,
}

impl InMemoryDataplane {
    /// Creates a fake with no injected failures.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a fake with selected failure injection.
    #[must_use]
    pub fn with_failures(fail_stage: bool, fail_apply: bool, fail_abort: bool) -> Self {
        let fake = Self::default();
        {
            let mut state = fake.state.borrow_mut();
            state.fail_stage = fail_stage;
            state.fail_apply = fail_apply;
            state.fail_abort = fail_abort;
        }
        fake
    }

    /// Returns the last applied generation.
    #[must_use]
    pub fn applied_generation(&self) -> Option<Generation> {
        self.state.borrow().applied
    }

    /// Returns the number of stage calls.
    #[must_use]
    pub fn stage_calls(&self) -> usize {
        self.state.borrow().staged.len()
    }

    /// Returns the number of abort calls.
    #[must_use]
    pub fn abort_calls(&self) -> usize {
        self.state.borrow().aborted.len()
    }

    /// Injects a dry-run failure.
    #[must_use]
    pub fn with_dry_run_failure(self) -> Self {
        self.state.borrow_mut().fail_dry_run = true;
        self
    }
}

impl DataplaneClient for InMemoryDataplane {
    fn dry_run(&self, _state: &DesiredState) -> Result<(), DpError> {
        if self.state.borrow().fail_dry_run {
            return Err(DpError::StageRejected(
                "injected dry-run failure".to_owned(),
            ));
        }
        Ok(())
    }

    fn stage(&self, state: &DesiredState) -> Result<StageToken, DpError> {
        let mut fake = self.state.borrow_mut();
        if fake.fail_stage {
            return Err(DpError::StageRejected("injected stage failure".to_owned()));
        }
        fake.next_token += 1;
        let token = StageToken {
            generation: state.generation,
            token: fake.next_token,
        };
        fake.staged.push(token);
        Ok(token)
    }

    fn apply(&self, token: StageToken) -> Result<(), DpError> {
        let mut fake = self.state.borrow_mut();
        if fake.fail_apply {
            return Err(DpError::ApplyFailed("injected apply failure".to_owned()));
        }
        if !fake.staged.contains(&token) {
            return Err(DpError::StaleGeneration {
                requested: token.generation,
                current: fake.applied.unwrap_or_default(),
            });
        }
        fake.applied = Some(token.generation);
        Ok(())
    }

    fn abort(&self, token: StageToken) -> Result<(), DpError> {
        let mut fake = self.state.borrow_mut();
        if fake.fail_abort {
            return Err(DpError::AbortFailed("injected abort failure".to_owned()));
        }
        fake.aborted.push(token);
        Ok(())
    }
}

impl fmt::Display for StageToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.generation, self.token)
    }
}

#[cfg(test)]
mod tests {
    use super::{DataplaneClient, DesiredState, DpError, InMemoryDataplane};
    use vrouter_common::Generation;

    fn state(generation: u64) -> DesiredState {
        DesiredState {
            generation: Generation::new(generation),
            config_json: "{}".to_owned(),
        }
    }

    #[test]
    fn stage_apply_abort_are_recorded() {
        let dp = InMemoryDataplane::new();
        dp.dry_run(&state(1)).expect("dry-run");
        let token = dp.stage(&state(1)).expect("stage");
        dp.apply(token).expect("apply");
        assert_eq!(dp.applied_generation(), Some(Generation::new(1)));
        let token = dp.stage(&state(2)).expect("stage");
        dp.abort(token).expect("abort");
        assert_eq!(dp.stage_calls(), 2);
        assert_eq!(dp.abort_calls(), 1);
    }

    #[test]
    fn injected_failures_are_reported_with_registered_codes() {
        let dp = InMemoryDataplane::with_failures(true, false, false);
        let error = dp.stage(&state(1)).expect_err("stage must fail");
        assert_eq!(error.code().as_str(), "VR-DP-1303");

        let dp = InMemoryDataplane::with_failures(false, true, false);
        let token = dp.stage(&state(1)).expect("stage");
        let error = dp.apply(token).expect_err("apply must fail");
        assert_eq!(error.code().as_str(), "VR-DP-1302");
        assert!(matches!(error, DpError::ApplyFailed(_)));
    }
}
