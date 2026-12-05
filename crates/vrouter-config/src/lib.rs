//! Candidate configuration model, schema/semantic validation and a pure commit state machine.
//!
//! Storage and dataplane programming are traits. The crate does not connect to PostgreSQL or VPP.

pub mod error;
pub mod manager;
pub mod model;
pub mod storage;

pub use error::ConfigError;
pub use manager::{CommitState, ConfigManager};
pub use model::{
    CandidateConfig, InterfaceConfig, ValidationIssue, ValidationReport, VrfConfig,
    CONFIG_SCHEMA_VERSION,
};
pub use storage::{ConfigStorage, InMemoryConfigStorage, StoredConfig};
