//! Configuration persistence trait and in-memory implementation.

use std::cell::RefCell;

use serde::{Deserialize, Serialize};
use vrouter_common::Generation;

use crate::error::ConfigError;
use crate::model::CandidateConfig;

/// Persisted configuration and its generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredConfig {
    /// Generation.
    pub generation: Generation,
    /// Configuration payload.
    pub config: CandidateConfig,
}

/// Startup/running configuration storage.
pub trait ConfigStorage {
    /// Loads the startup configuration.
    fn load_startup(&self) -> Result<Option<StoredConfig>, ConfigError>;
    /// Loads the running configuration.
    fn load_running(&self) -> Result<Option<StoredConfig>, ConfigError>;
    /// Saves the running configuration.
    fn save_running(&self, config: &StoredConfig) -> Result<(), ConfigError>;
    /// Saves the startup configuration.
    fn save_startup(&self, config: &StoredConfig) -> Result<(), ConfigError>;
}

/// In-memory storage for tests and early integration.
#[derive(Debug, Default)]
pub struct InMemoryConfigStorage {
    running: RefCell<Option<StoredConfig>>,
    startup: RefCell<Option<StoredConfig>>,
}

impl InMemoryConfigStorage {
    /// Creates empty storage.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates storage with a startup configuration.
    #[must_use]
    pub fn with_startup(config: StoredConfig) -> Self {
        Self {
            running: RefCell::new(Some(config.clone())),
            startup: RefCell::new(Some(config)),
        }
    }
}

impl ConfigStorage for InMemoryConfigStorage {
    fn load_startup(&self) -> Result<Option<StoredConfig>, ConfigError> {
        Ok(self.startup.borrow().clone())
    }

    fn load_running(&self) -> Result<Option<StoredConfig>, ConfigError> {
        Ok(self.running.borrow().clone())
    }

    fn save_running(&self, config: &StoredConfig) -> Result<(), ConfigError> {
        *self.running.borrow_mut() = Some(config.clone());
        Ok(())
    }

    fn save_startup(&self, config: &StoredConfig) -> Result<(), ConfigError> {
        *self.startup.borrow_mut() = Some(config.clone());
        Ok(())
    }
}
