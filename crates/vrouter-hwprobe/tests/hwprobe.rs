mod common;

use std::collections::BTreeMap;

use common::{signed_matrix, test_key, FixtureTree, MATRIX};
use vrouter_hwprobe::{
    build_snapshot, load_signed_matrix, load_signed_matrix_with_options, publish_snapshot,
    validate_snapshot, CommandError, CommandOutput, CommandRunner, MatrixError, MatrixLoadOptions,
    Probe, SnapshotBuild, SupportMatrixFile, SupportStatus, TrustStore,
};

const GENERATED_AT: &str = "2026-12-05T00:00:00Z";

fn signed_snapshot(tree: &FixtureTree, matrix_text: &str) -> SnapshotBuild {
    let fs = tree.fs();
    let inventory = Probe::new(&fs).inventory().expect("inventory");
    let (bytes, signature, trust) = signed_matrix(matrix_text);
    let matrix = load_signed_matrix(&bytes, &signature, &trust).expect("matrix");
    build_snapshot(&inventory, Some(&matrix), None, GENERATED_AT.to_owned(), 1)
}

#[test]
fn known_candidate_nic_is_candidate_and_admission_held() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let built = signed_snapshot(&tree, MATRIX);

    assert_eq!(built.snapshot.support_status, SupportStatus::Candidate);
    assert_eq!(
        built.snapshot.nic_capabilities[0].support_status,
        SupportStatus::Candidate
    );
    assert!(built.admission.held);
    assert!(built.admission.allowed_bdfs.is_empty());
    validate_snapshot(&built.snapshot).expect("schema-valid snapshot");
}

#[test]
fn signed_supported_row_is_admitted_from_matrix_data() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let matrix = MATRIX
        .replace(
            "qualification_status: candidate",
            "qualification_status: supported",
        )
        .replace(
            "allow_dataplane_attach: false",
            "allow_dataplane_attach: true",
        );
    let built = signed_snapshot(&tree, &matrix);

    assert_eq!(built.snapshot.support_status, SupportStatus::Supported);
    assert_eq!(
        built.snapshot.nic_capabilities[0].support_status,
        SupportStatus::Supported
    );
    assert!(!built.admission.held);
    assert_eq!(built.admission.allowed_bdfs, vec!["0000:3b:00.0"]);
}

#[test]
fn unknown_pci_identity_is_unvalidated_and_never_admitted() {
    let tree = FixtureTree::new();
    tree.standard_host();
    tree.write("/sys/bus/pci/devices/0000:3b:00.0/device", "0xffff\n");
    let built = signed_snapshot(&tree, MATRIX);

    assert_eq!(
        built.snapshot.nic_capabilities[0].support_status,
        SupportStatus::Unvalidated
    );
    assert!(built.admission.held);
    assert!(built.admission.allowed_bdfs.is_empty());
}

#[test]
fn bad_matrix_signature_is_refused_and_all_nics_are_unsupported() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let fs = tree.fs();
    let inventory = Probe::new(&fs).inventory().expect("inventory");
    let (bytes, signature, trust) = signed_matrix(MATRIX);
    let mut broken = signature;
    broken.replace_range(0..1, if broken.starts_with('0') { "1" } else { "0" });
    let error = load_signed_matrix(&bytes, &broken, &trust).expect_err("signature must fail");
    assert_eq!(error.code().as_str(), "VR-HW-1106");

    let built = build_snapshot(&inventory, None, Some(&error), GENERATED_AT.to_owned(), 1);
    assert_eq!(built.snapshot.support_status, SupportStatus::Unsupported);
    assert_eq!(
        built.snapshot.nic_capabilities[0].support_status,
        SupportStatus::Unsupported
    );
    assert!(built.admission.held);
    assert!(built
        .snapshot
        .discovery_errors
        .iter()
        .any(|error| error.contains("VR-HW-1106")));
}

#[test]
fn unsigned_candidate_matrix_is_not_trusted() {
    let trust = TrustStore::new();
    let candidate = include_str!("../../../docs/01-architecture/nic-candidate-matrix.yaml");
    let error = load_signed_matrix(candidate.as_bytes(), "", &trust)
        .expect_err("unsigned matrix must be refused");
    assert_eq!(error.code().as_str(), "VR-HW-1106");

    let parsed: SupportMatrixFile = serde_yaml::from_str(candidate).expect("candidate format");
    assert_eq!(parsed.devices.len(), 8);
}

#[test]
fn schema_violation_is_rejected_before_publication() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let mut built = signed_snapshot(&tree, MATRIX);
    built.snapshot.nic_capabilities[0].pci_bdf = "not-a-bdf".to_owned();
    assert!(validate_snapshot(&built.snapshot).is_err());
}

#[test]
fn missing_pcie_information_is_reported_and_admission_is_held() {
    let tree = FixtureTree::new();
    tree.standard_host();
    tree.remove("/sys/bus/pci/devices/0000:3b:00.0/current_link_speed");
    tree.remove("/sys/bus/pci/devices/0000:3b:00.0/current_link_width");
    let built = signed_snapshot(&tree, MATRIX);

    assert_eq!(
        built.snapshot.nic_capabilities[0].support_status,
        SupportStatus::Candidate
    );
    assert!(built.snapshot.nic_capabilities[0]
        .support_reasons
        .iter()
        .any(|reason| reason.contains("PCIe")));
    assert!(built.admission.held);
}

#[test]
fn numa_mismatch_is_fail_closed() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let matrix = MATRIX.replace(
        "qualification_status: candidate",
        "host_constraints:\n      numa_node: 1\n    qualification_status: candidate",
    );
    let built = signed_snapshot(&tree, &matrix);

    assert_eq!(
        built.snapshot.nic_capabilities[0].support_status,
        SupportStatus::Unsupported
    );
    assert!(built.admission.held);
    assert!(built.snapshot.nic_capabilities[0]
        .support_reasons
        .iter()
        .any(|reason| reason.contains("VR-HW-1203")));
}

#[test]
fn missing_pci_inventory_fails_closed() {
    let tree = FixtureTree::new();
    let fs = tree.fs();
    let error = Probe::new(&fs).inventory().expect_err("missing PCI root");
    assert_eq!(error.code().as_str(), "VR-HW-1105");
}

#[test]
fn snapshot_is_published_atomically_and_revalidated() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let built = signed_snapshot(&tree, MATRIX);
    let path = tree.root().join("run/vrouter/hwcaps-host.json");
    publish_snapshot(&built.snapshot, &path).expect("publish");
    let text = std::fs::read_to_string(&path).expect("read snapshot");
    let parsed: vrouter_hwprobe::HwcapsSnapshot = serde_json::from_str(&text).expect("parse");
    validate_snapshot(&parsed).expect("published schema");
    assert_eq!(parsed.inventory_generation, 1);
}

#[test]
fn matrix_error_codes_are_registered() {
    assert_eq!(MatrixError::MissingKeyId.code().as_str(), "VR-HW-1106");
    let conflict = MatrixError::SequenceConflict {
        sequence: 1,
        expected_sha256: "a".repeat(64),
        actual_sha256: "b".repeat(64),
    };
    assert_eq!(conflict.code().as_str(), "VR-HW-1114");
}

#[test]
fn expired_matrix_is_rejected_with_expiry_code() {
    let matrix = MATRIX.replace(
        "not_after: \"2099-12-31T23:59:59Z\"",
        "not_after: \"2020-01-01T00:00:00Z\"",
    );
    let (bytes, signature, trust) = signed_matrix(&matrix);
    let now = vrouter_common::time::parse_rfc3339("2026-12-05T00:00:00Z").expect("time");
    let error = load_signed_matrix_with_options(
        &bytes,
        &signature,
        &trust,
        MatrixLoadOptions {
            now,
            state_path: None,
        },
    )
    .expect_err("expired matrix must be rejected");
    assert_eq!(error.code().as_str(), "VR-HW-1110");

    let tree = FixtureTree::new();
    tree.standard_host();
    let fs = tree.fs();
    let inventory = Probe::new(&fs).inventory().expect("inventory");
    let built = build_snapshot(&inventory, None, Some(&error), GENERATED_AT.to_owned(), 1);
    assert!(built.admission.held);
    assert!(built
        .snapshot
        .discovery_errors
        .iter()
        .any(|reason| reason.contains("VR-HW-1110")));
}

#[test]
fn replayed_matrix_sequence_is_rejected_and_state_is_persisted() {
    let tree = FixtureTree::new();
    let state = tree.root().join("state/matrix-sequence");
    let now = vrouter_common::time::parse_rfc3339("2026-12-05T00:00:00Z").expect("time");
    let (bytes, signature, trust) = signed_matrix(MATRIX);
    load_signed_matrix_with_options(
        &bytes,
        &signature,
        &trust,
        MatrixLoadOptions {
            now,
            state_path: Some(&state),
        },
    )
    .expect("first matrix");
    let persisted = std::fs::read_to_string(&state).expect("state");
    let (sequence, digest) = persisted.trim().split_once(' ').expect("sequence digest");
    assert_eq!(sequence, "1");
    assert_eq!(digest.len(), 64);

    let replayed = MATRIX.replace("sequence: 1", "sequence: 0");
    let (bytes, signature, trust) = signed_matrix(&replayed);
    let error = load_signed_matrix_with_options(
        &bytes,
        &signature,
        &trust,
        MatrixLoadOptions {
            now,
            state_path: Some(&state),
        },
    )
    .expect_err("older sequence must be rejected");
    assert_eq!(error.code().as_str(), "VR-HW-1111");
    assert_eq!(std::fs::read_to_string(&state).expect("state"), persisted);
}

#[test]
fn reused_sequence_with_different_digest_is_rejected() {
    let tree = FixtureTree::new();
    let state = tree.root().join("state/matrix-sequence");
    let now = vrouter_common::time::parse_rfc3339("2026-12-05T00:00:00Z").expect("time");
    let (bytes, signature, trust) = signed_matrix(MATRIX);
    load_signed_matrix_with_options(
        &bytes,
        &signature,
        &trust,
        MatrixLoadOptions {
            now,
            state_path: Some(&state),
        },
    )
    .expect("first matrix");
    let persisted = std::fs::read_to_string(&state).expect("state");

    let changed = MATRIX.replace(
        "product_name: Intel Ethernet Network Adapter E810-CQDA2",
        "product_name: Intel Ethernet Network Adapter E810-CQDA2 (changed)",
    );
    let (bytes, signature, trust) = signed_matrix(&changed);
    let error = load_signed_matrix_with_options(
        &bytes,
        &signature,
        &trust,
        MatrixLoadOptions {
            now,
            state_path: Some(&state),
        },
    )
    .expect_err("same sequence with a different digest must be rejected");
    assert_eq!(error.code().as_str(), "VR-HW-1114");
    assert_eq!(std::fs::read_to_string(&state).expect("state"), persisted);
}

#[test]
fn legacy_sequence_only_state_is_accepted_and_upgraded() {
    let tree = FixtureTree::new();
    let state = tree.root().join("state/matrix-sequence");
    tree.write("/state/matrix-sequence", "1\n");
    let now = vrouter_common::time::parse_rfc3339("2026-12-05T00:00:00Z").expect("time");
    let (bytes, signature, trust) = signed_matrix(MATRIX);
    load_signed_matrix_with_options(
        &bytes,
        &signature,
        &trust,
        MatrixLoadOptions {
            now,
            state_path: Some(&state),
        },
    )
    .expect("legacy sequence state");
    let persisted = std::fs::read_to_string(&state).expect("state");
    assert!(persisted.trim().starts_with("1 "));
    assert_eq!(
        persisted.trim().split_once(' ').expect("digest").1.len(),
        64
    );
}

#[test]
fn duplicate_pci_identity_rows_are_rejected() {
    let duplicate = MATRIX.to_owned()
        + r#"  - vendor: Intel
    pci_vendor_id: "8086"
    product_name: Duplicate identity
    port_count: 2
    pmd: ice
    pci_identity:
      device_id: "1592"
      subsystem_vendor_id: "8086"
      subsystem_device_id: "0002"
    qualification_status: candidate
    allow_dataplane_attach: false
"#;
    let (bytes, signature, trust) = signed_matrix(&duplicate);
    let error = load_signed_matrix(&bytes, &signature, &trust).expect_err("duplicate must fail");
    assert_eq!(error.code().as_str(), "VR-HW-1112");
}

#[test]
fn missing_matrix_is_unvalidated_and_admission_held() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let fs = tree.fs();
    let inventory = Probe::new(&fs).inventory().expect("inventory");
    let built = build_snapshot(&inventory, None, None, GENERATED_AT.to_owned(), 1);
    assert_eq!(built.snapshot.support_status, SupportStatus::Unvalidated);
    assert_eq!(
        built.snapshot.nic_capabilities[0].support_status,
        SupportStatus::Unvalidated
    );
    assert!(built.admission.held);
    assert!(built
        .snapshot
        .support_reasons
        .iter()
        .any(|reason| reason.contains("not provided")));
}

#[test]
fn matrix_state_write_failure_is_fail_closed() {
    let tree = FixtureTree::new();
    tree.write("/not-a-directory", "file");
    let state = tree.root().join("not-a-directory/matrix-sequence");
    let now = vrouter_common::time::parse_rfc3339("2026-12-05T00:00:00Z").expect("time");
    let (bytes, signature, trust) = signed_matrix(MATRIX);
    let error = load_signed_matrix_with_options(
        &bytes,
        &signature,
        &trust,
        MatrixLoadOptions {
            now,
            state_path: Some(&state),
        },
    )
    .expect_err("unwritable state must fail closed");
    assert_eq!(error.code().as_str(), "VR-HW-1113");
}

struct FixtureCommands {
    outputs: BTreeMap<(String, Vec<String>), Result<CommandOutput, CommandError>>,
}

impl FixtureCommands {
    fn new() -> Self {
        Self {
            outputs: BTreeMap::new(),
        }
    }

    fn insert(&mut self, program: &str, args: &[&str], stdout: &str) {
        self.outputs.insert(
            (
                program.to_owned(),
                args.iter().map(|arg| (*arg).to_owned()).collect(),
            ),
            Ok(CommandOutput {
                success: true,
                stdout: stdout.to_owned(),
                stderr: String::new(),
            }),
        );
    }
}

impl CommandRunner for FixtureCommands {
    fn output(&self, program: &str, args: &[&str]) -> Result<CommandOutput, CommandError> {
        let key = (
            program.to_owned(),
            args.iter().map(|arg| (*arg).to_owned()).collect(),
        );
        self.outputs.get(&key).cloned().unwrap_or_else(|| {
            Err(CommandError::NotFound {
                program: program.to_owned(),
            })
        })
    }
}

#[test]
fn collectors_fill_versions_and_missing_commands_are_non_fatal() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let fs = tree.fs();
    let mut commands = FixtureCommands::new();
    commands.insert(
        "ethtool",
        &["-i", "eth0"],
        "driver: ice\nversion: 1.12.6\nfirmware-version: 4.20\n",
    );
    commands.insert(
        "devlink",
        &["dev", "info", "pci/0000:3b:00.0"],
        "pci/0000:3b:00.0:\n  versions:\n    running:\n      fw.version 4.20\n      fw.nvm 4.20\n",
    );
    let inventory = Probe::with_collectors(&fs, &commands)
        .inventory()
        .expect("inventory");
    assert_eq!(inventory.nics[0].driver_version.as_deref(), Some("1.12.6"));
    assert_eq!(inventory.nics[0].firmware_version.as_deref(), Some("4.20"));
    assert_eq!(inventory.nics[0].nvm_version.as_deref(), Some("4.20"));

    let missing = FixtureCommands::new();
    let inventory = Probe::with_collectors(&fs, &missing)
        .inventory()
        .expect("inventory without commands");
    assert!(inventory
        .discovery_errors
        .iter()
        .any(|reason| reason.contains("ethtool") && reason.contains("not found")));
    assert!(inventory
        .discovery_errors
        .iter()
        .any(|reason| reason.contains("devlink") && reason.contains("not found")));
}

#[test]
fn support_matrix_schema_requires_sequence_and_not_after() {
    let candidate = include_str!("../../../docs/01-architecture/nic-candidate-matrix.yaml");
    let parsed: SupportMatrixFile = serde_yaml::from_str(candidate).expect("candidate format");
    assert_eq!(parsed.sequence, 1);
    assert!(!parsed.not_after.is_empty());
    assert_eq!(
        hex::encode(&test_key().pk[..]).len(),
        64,
        "fixture key is hex-encoded"
    );
}

#[test]
fn candidate_matrix_matches_support_matrix_schema() {
    let schema: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/01-architecture/support-matrix-v1.schema.json"
    ))
    .expect("support matrix schema");
    let candidate: serde_yaml::Value = serde_yaml::from_str(include_str!(
        "../../../docs/01-architecture/nic-candidate-matrix.yaml"
    ))
    .expect("candidate matrix");
    let instance = serde_json::to_value(candidate).expect("matrix JSON");
    let validator = jsonschema::validator_for(&schema).expect("schema compile");
    let errors: Vec<String> = validator
        .iter_errors(&instance)
        .map(|error| error.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}
