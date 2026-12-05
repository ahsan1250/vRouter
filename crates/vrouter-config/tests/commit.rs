use vrouter_common::Generation;
use vrouter_config::{
    CandidateConfig, ConfigError, ConfigManager, ConfigStorage, InMemoryConfigStorage,
    InterfaceConfig, StoredConfig, VrfConfig, CONFIG_SCHEMA_VERSION,
};
use vrouter_dp::InMemoryDataplane;

fn config() -> CandidateConfig {
    CandidateConfig {
        schema_version: CONFIG_SCHEMA_VERSION.to_owned(),
        interfaces: vec![InterfaceConfig {
            name: "Ethernet0/0/0".to_owned(),
            vrf: 0,
            mtu: 9000,
            enabled: true,
            addresses: vec!["192.0.2.1/24".to_owned()],
        }],
        vrfs: vec![VrfConfig {
            id: 0,
            name: "default".to_owned(),
        }],
    }
}

fn manager() -> ConfigManager {
    let storage = InMemoryConfigStorage::with_startup(StoredConfig {
        generation: Generation::ZERO,
        config: CandidateConfig::default(),
    });
    ConfigManager::bootstrap(Box::new(storage), Box::new(InMemoryDataplane::new()))
        .expect("bootstrap")
}

#[test]
fn schema_and_semantic_validation_report_registered_codes() {
    let mut invalid = config();
    invalid.schema_version = "wrong".to_owned();
    invalid.interfaces[0].mtu = 100;
    invalid.interfaces[0].vrf = 99;
    invalid.interfaces.push(invalid.interfaces[0].clone());
    let report = invalid.validate();
    assert!(!report.is_valid());
    assert!(report
        .issues
        .iter()
        .any(|issue| issue.code.as_str() == "VR-CFG-2001"));
    assert!(report
        .issues
        .iter()
        .any(|issue| issue.code.as_str() == "VR-CFG-2002"));
    assert!(report
        .issues
        .iter()
        .any(|issue| issue.code.as_str() == "VR-CFG-2003"));
}

#[test]
fn generation_mismatch_is_rejected() {
    let mut manager = manager();
    let error = manager
        .apply_candidate(Generation::new(99), config())
        .expect_err("must reject stale base");
    assert_eq!(error.code().as_str(), "VR-CFG-2004");
}

#[test]
fn commit_success_updates_running_generation() {
    let mut manager = manager();
    let generation = manager
        .apply_candidate(Generation::ZERO, config())
        .expect("candidate");
    assert!(manager.validate_candidate().is_valid());
    manager.prepare().expect("prepare");
    let committed = manager.commit().expect("commit");
    assert_eq!(committed, generation);
    assert_eq!(manager.running_generation(), generation);
    assert_eq!(manager.running().config.interfaces.len(), 1);
}

#[test]
fn dry_run_failure_returns_cfg_2006() {
    let storage = InMemoryConfigStorage::new();
    let dp = InMemoryDataplane::new().with_dry_run_failure();
    let mut manager = ConfigManager::bootstrap(Box::new(storage), Box::new(dp)).expect("bootstrap");
    manager
        .apply_candidate(Generation::ZERO, config())
        .expect("candidate");
    assert!(manager.validate_candidate().is_valid());
    let error = manager.prepare().expect_err("dry-run must fail");
    assert_eq!(error.code().as_str(), "VR-CFG-2006");
}

#[test]
fn apply_failure_returns_cfg_2005() {
    let storage = InMemoryConfigStorage::new();
    let dp = InMemoryDataplane::with_failures(false, true, false);
    let mut manager = ConfigManager::bootstrap(Box::new(storage), Box::new(dp)).expect("bootstrap");
    manager
        .apply_candidate(Generation::ZERO, config())
        .expect("candidate");
    assert!(manager.validate_candidate().is_valid());
    manager.prepare().expect("prepare");
    let error = manager.commit().expect_err("apply must fail");
    assert_eq!(error.code().as_str(), "VR-CFG-2005");
}

#[test]
fn rollback_without_target_returns_cfg_2007() {
    let mut manager = manager();
    let error = manager.rollback().expect_err("no rollback target");
    assert_eq!(error.code().as_str(), "VR-CFG-2007");
}

#[test]
fn rollback_restores_previous_running_config() {
    let mut manager = manager();
    let first = config();
    manager
        .apply_candidate(Generation::ZERO, first.clone())
        .expect("candidate");
    assert!(manager.validate_candidate().is_valid());
    manager.prepare().expect("prepare");
    manager.commit().expect("commit");

    let mut second = first;
    second.interfaces[0].mtu = 1500;
    manager
        .apply_candidate(manager.candidate_generation(), second)
        .expect("candidate");
    assert!(manager.validate_candidate().is_valid());
    manager.prepare().expect("prepare");
    manager.commit().expect("commit");
    manager.rollback().expect("rollback");
    assert_eq!(manager.running().config.interfaces[0].mtu, 9000);
}

#[test]
fn storage_failure_triggers_compensation() {
    struct FailingStorage;

    impl ConfigStorage for FailingStorage {
        fn load_startup(&self) -> Result<Option<StoredConfig>, ConfigError> {
            Ok(None)
        }

        fn load_running(&self) -> Result<Option<StoredConfig>, ConfigError> {
            Ok(None)
        }

        fn save_running(&self, _config: &StoredConfig) -> Result<(), ConfigError> {
            Err(ConfigError::Storage("injected".to_owned()))
        }

        fn save_startup(&self, _config: &StoredConfig) -> Result<(), ConfigError> {
            Err(ConfigError::Storage("injected".to_owned()))
        }
    }

    let mut manager =
        ConfigManager::bootstrap(Box::new(FailingStorage), Box::new(InMemoryDataplane::new()))
            .expect("bootstrap");
    manager
        .apply_candidate(Generation::ZERO, config())
        .expect("candidate");
    assert!(manager.validate_candidate().is_valid());
    manager.prepare().expect("prepare");
    let error = manager.commit().expect_err("storage must fail");
    assert_eq!(error.code().as_str(), "VR-CFG-2005");
}
