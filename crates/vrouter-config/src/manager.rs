//! Pure candidate/validate/stage/commit state machine.

use vrouter_common::Generation;
use vrouter_dp::{DataplaneClient, DesiredState, StageToken};

use crate::error::ConfigError;
use crate::model::{CandidateConfig, ValidationReport};
use crate::storage::{ConfigStorage, StoredConfig};

/// Commit state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitState {
    /// No candidate is being worked on.
    Idle,
    /// Candidate accepted but not validated.
    Candidate,
    /// Candidate passed validation.
    Validated,
    /// Candidate staged in the dataplane.
    Staged(StageToken),
    /// Candidate committed.
    Committed,
    /// Previous running configuration restored.
    RolledBack,
    /// Last operation failed; state is not authoritative.
    Failed(String),
}

/// Configuration manager with a pure candidate/validate/stage/commit state machine.
pub struct ConfigManager {
    storage: Box<dyn ConfigStorage>,
    dataplane: Box<dyn DataplaneClient>,
    candidate: CandidateConfig,
    candidate_generation: Generation,
    running: StoredConfig,
    previous_running: Option<StoredConfig>,
    state: CommitState,
}

impl ConfigManager {
    /// Loads startup/running configuration and creates a manager.
    pub fn bootstrap(
        storage: Box<dyn ConfigStorage>,
        dataplane: Box<dyn DataplaneClient>,
    ) -> Result<Self, ConfigError> {
        let startup = storage.load_startup()?;
        let running = match storage.load_running()? {
            Some(running) => running,
            None => startup.unwrap_or_else(|| StoredConfig {
                generation: Generation::ZERO,
                config: CandidateConfig::default(),
            }),
        };
        let candidate_generation = running.generation;
        Ok(Self {
            storage,
            dataplane,
            candidate: running.config.clone(),
            candidate_generation,
            running,
            previous_running: None,
            state: CommitState::Idle,
        })
    }

    /// Returns the running configuration.
    #[must_use]
    pub const fn running(&self) -> &StoredConfig {
        &self.running
    }

    /// Returns the candidate configuration.
    #[must_use]
    pub const fn candidate(&self) -> &CandidateConfig {
        &self.candidate
    }

    /// Returns the candidate generation.
    #[must_use]
    pub const fn candidate_generation(&self) -> Generation {
        self.candidate_generation
    }

    /// Returns the running generation.
    #[must_use]
    pub const fn running_generation(&self) -> Generation {
        self.running.generation
    }

    /// Returns the current state.
    #[must_use]
    pub const fn state(&self) -> &CommitState {
        &self.state
    }

    /// Replaces the candidate if the caller's base generation matches.
    pub fn apply_candidate(
        &mut self,
        base_generation: Generation,
        config: CandidateConfig,
    ) -> Result<Generation, ConfigError> {
        if base_generation != self.candidate_generation {
            return Err(ConfigError::GenerationMismatch {
                expected: self.candidate_generation,
                actual: base_generation,
            });
        }
        let next = self
            .candidate_generation
            .next()
            .ok_or_else(|| ConfigError::CommitFailed("generation overflow".to_owned()))?;
        self.candidate = config;
        self.candidate_generation = next;
        self.state = CommitState::Candidate;
        Ok(next)
    }

    /// Validates the current candidate and advances the state when valid.
    pub fn validate_candidate(&mut self) -> ValidationReport {
        let report = self.candidate.validate();
        if report.is_valid() {
            self.state = CommitState::Validated;
        } else {
            self.state = CommitState::Candidate;
        }
        report
    }

    /// Runs dataplane dry-run and stages the validated candidate.
    pub fn prepare(&mut self) -> Result<(), ConfigError> {
        if self.state != CommitState::Validated {
            return Err(ConfigError::InvalidState(
                "prepare requires a validated candidate".to_owned(),
            ));
        }
        let desired = self.desired_state()?;
        if let Err(error) = self.dataplane.dry_run(&desired) {
            self.state = CommitState::Failed(error.to_string());
            return Err(ConfigError::DryRunRejected(error.to_string()));
        }
        match self.dataplane.stage(&desired) {
            Ok(token) => {
                self.state = CommitState::Staged(token);
                Ok(())
            }
            Err(error) => {
                self.state = CommitState::Failed(error.to_string());
                Err(ConfigError::DryRunRejected(error.to_string()))
            }
        }
    }

    /// Applies the staged candidate and persists it as running.
    pub fn commit(&mut self) -> Result<Generation, ConfigError> {
        let token = match &self.state {
            CommitState::Staged(token) => *token,
            _ => {
                return Err(ConfigError::InvalidState(
                    "commit requires a staged candidate".to_owned(),
                ))
            }
        };
        if let Err(error) = self.dataplane.apply(token) {
            let _ = self.dataplane.abort(token);
            self.state = CommitState::Failed(error.to_string());
            return Err(ConfigError::CommitFailed(error.to_string()));
        }

        let next = StoredConfig {
            generation: self.candidate_generation,
            config: self.candidate.clone(),
        };
        if let Err(error) = self.storage.save_running(&next) {
            self.compensate(&error)?;
            return Err(error);
        }
        self.previous_running = Some(self.running.clone());
        self.running = next;
        self.state = CommitState::Committed;
        Ok(self.running.generation)
    }

    /// Persists the running configuration as startup.
    pub fn save_startup(&self) -> Result<(), ConfigError> {
        self.storage.save_startup(&self.running)
    }

    /// Rolls back to the previous running configuration.
    pub fn rollback(&mut self) -> Result<Generation, ConfigError> {
        let target = self
            .previous_running
            .clone()
            .ok_or(ConfigError::RollbackTargetNotFound)?;
        let next_generation = self
            .running
            .generation
            .next()
            .ok_or_else(|| ConfigError::CommitFailed("generation overflow".to_owned()))?;
        let desired = DesiredState {
            generation: next_generation,
            config_json: target.config.to_json()?,
        };
        self.dataplane.dry_run(&desired)?;
        let token = self.dataplane.stage(&desired)?;
        self.dataplane.apply(token)?;
        let restored = StoredConfig {
            generation: next_generation,
            config: target.config,
        };
        self.storage.save_running(&restored)?;
        self.running = restored;
        self.previous_running = None;
        self.state = CommitState::RolledBack;
        Ok(next_generation)
    }

    fn desired_state(&self) -> Result<DesiredState, ConfigError> {
        Ok(DesiredState {
            generation: self.candidate_generation,
            config_json: self.candidate.to_json()?,
        })
    }

    fn compensate(&mut self, original: &ConfigError) -> Result<(), ConfigError> {
        let previous = self.running.clone();
        let desired = DesiredState {
            generation: previous.generation,
            config_json: previous.config.to_json()?,
        };
        let dataplane_result = self
            .dataplane
            .dry_run(&desired)
            .and_then(|()| self.dataplane.stage(&desired))
            .and_then(|token| self.dataplane.apply(token));
        if let Err(error) = dataplane_result {
            let message = format!("{original}; compensation failed: {error}");
            self.state = CommitState::Failed(message.clone());
            return Err(ConfigError::CommitFailed(message));
        }
        if let Err(error) = self.storage.save_running(&previous) {
            let message = format!("{original}; compensation failed: {error}");
            self.state = CommitState::Failed(message.clone());
            return Err(ConfigError::CommitFailed(message));
        }
        self.state = CommitState::Failed(original.to_string());
        Ok(())
    }
}
