mod common;

use common::{signed_matrix, FixtureTree, MATRIX};
use vrouter_hwprobe::{
    build_snapshot, load_signed_matrix, publish_snapshot, validate_snapshot, MatrixError, Probe,
    SnapshotBuild, SupportMatrixFile, SupportStatus, TrustStore,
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
}
