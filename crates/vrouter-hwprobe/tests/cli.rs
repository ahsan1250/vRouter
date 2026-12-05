mod common;

use std::path::PathBuf;
use std::process::{Command, Output};

use common::{signed_matrix, test_key, FixtureTree, MATRIX};

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_vrouter-hwprobe")
}

fn write_signed_matrix(tree: &FixtureTree, text: &str) -> (PathBuf, PathBuf, PathBuf) {
    let (_, signature, _) = signed_matrix(text);
    tree.write("/matrix.yaml", text);
    tree.write("/signature.hex", &signature);
    tree.write("/trust/test-key", &hex::encode(&test_key().pk[..]));
    (
        tree.root().join("matrix.yaml"),
        tree.root().join("signature.hex"),
        tree.root().join("trust"),
    )
}

fn run(tree: &FixtureTree, args: &[&str]) -> Output {
    let state = tree.root().join("state/matrix-sequence");
    Command::new(binary())
        .arg("probe")
        .arg("--sysfs-root")
        .arg(tree.root())
        .arg("--state-file")
        .arg(state)
        .args(args)
        .output()
        .expect("run vrouter-hwprobe")
}

fn json(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).expect("JSON output")
}

#[test]
fn no_matrix_is_unvalidated_and_admission_held() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let output = run(&tree, &["--format", "json"]);
    assert_eq!(output.status.code(), Some(0));
    let value = json(&output);
    assert_eq!(value["support_status"], "unvalidated");
    assert_eq!(value["admission"]["held"], true);
    assert_eq!(
        value["admission"]["allowed_bdfs"].as_array().unwrap().len(),
        0
    );
}

#[test]
fn expired_matrix_exits_3_and_writes_snapshot_reason() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let expired = MATRIX.replace(
        "not_after: \"2099-12-31T23:59:59Z\"",
        "not_after: \"2020-01-01T00:00:00Z\"",
    );
    let (matrix, signature, trust) = write_signed_matrix(&tree, &expired);
    let output = run(
        &tree,
        &[
            "--matrix",
            matrix.to_str().unwrap(),
            "--signature",
            signature.to_str().unwrap(),
            "--trust-keys",
            trust.to_str().unwrap(),
            "--format",
            "json",
        ],
    );
    assert_eq!(output.status.code(), Some(3));
    let value = json(&output);
    assert_eq!(value["admission"]["held"], true);
    assert!(value["discovery_errors"]
        .as_array()
        .unwrap()
        .iter()
        .any(|reason| reason.as_str().unwrap().contains("VR-HW-1110")));
}

#[test]
fn replayed_sequence_exits_3_and_keeps_last_accepted_state() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let state = tree.root().join("state/matrix-sequence");
    tree.write("/state/matrix-sequence", "5\n");
    let (matrix, signature, trust) = write_signed_matrix(&tree, MATRIX);
    let output = run(
        &tree,
        &[
            "--matrix",
            matrix.to_str().unwrap(),
            "--signature",
            signature.to_str().unwrap(),
            "--trust-keys",
            trust.to_str().unwrap(),
            "--format",
            "json",
        ],
    );
    assert_eq!(output.status.code(), Some(3));
    let value = json(&output);
    assert!(value["discovery_errors"]
        .as_array()
        .unwrap()
        .iter()
        .any(|reason| reason.as_str().unwrap().contains("VR-HW-1111")));
    assert_eq!(std::fs::read_to_string(state).unwrap().trim(), "5");
}

#[test]
fn duplicate_identity_exits_3() {
    let tree = FixtureTree::new();
    tree.standard_host();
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
    let (matrix, signature, trust) = write_signed_matrix(&tree, &duplicate);
    let output = run(
        &tree,
        &[
            "--matrix",
            matrix.to_str().unwrap(),
            "--signature",
            signature.to_str().unwrap(),
            "--trust-keys",
            trust.to_str().unwrap(),
            "--format",
            "json",
        ],
    );
    assert_eq!(output.status.code(), Some(3));
    assert!(json(&output)["discovery_errors"]
        .as_array()
        .unwrap()
        .iter()
        .any(|reason| reason.as_str().unwrap().contains("VR-HW-1112")));
}

#[test]
fn text_output_lists_nic_facts_and_never_claims_support() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let output = run(&tree, &["--format", "text"]);
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).expect("utf8");
    assert!(text.contains("NIC 0000:3b:00.0"));
    assert!(text.contains("driver: ice"));
    assert!(text.contains("status: unvalidated"));
    assert!(text.contains("admission: HELD"));
    assert!(!text.contains("status: supported"));
}

#[test]
fn output_path_is_an_atomic_json_snapshot() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let path = tree.root().join("run/hwcaps.json");
    let output = run(
        &tree,
        &["--format", "json", "--output", path.to_str().unwrap()],
    );
    assert_eq!(output.status.code(), Some(0));
    let value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("snapshot")).expect("json");
    assert_eq!(value["support_status"], "unvalidated");
    assert_eq!(value["admission"]["held"], true);
}

#[test]
fn matrix_without_signature_is_usage_error() {
    let tree = FixtureTree::new();
    tree.standard_host();
    let matrix = tree.root().join("matrix.yaml");
    let output = run(&tree, &["--matrix", matrix.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn missing_inventory_is_probe_failure() {
    let tree = FixtureTree::new();
    let output = run(&tree, &["--format", "json"]);
    assert_eq!(output.status.code(), Some(4));
}
