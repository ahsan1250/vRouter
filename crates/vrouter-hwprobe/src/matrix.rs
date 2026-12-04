use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use ed25519_dalek::{Signature, VerifyingKey};
use fs2::FileExt;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};

const ENVELOPE_SCHEMA: &str = "vrouter.nic-support-matrix-envelope/v1";
const PAYLOAD_SCHEMA: &str = "vrouter.nic-support-matrix/v1";

#[derive(Debug, Clone)]
pub struct MatrixMetadata {
    pub id: String,
    pub version: String,
    pub generation: u64,
    pub sha256: String,
    pub key_id: String,
    pub signature_valid: bool,
    pub payload: Option<Value>,
}

impl MatrixMetadata {
    pub fn not_installed() -> Self {
        Self {
            id: "not-installed".to_owned(),
            version: "0.0.0".to_owned(),
            generation: 0,
            sha256: "0".repeat(64),
            key_id: "not-installed".to_owned(),
            signature_valid: false,
            payload: None,
        }
    }

    pub fn as_json(&self) -> Value {
        json!({
            "id": self.id,
            "version": self.version,
            "generation": self.generation,
            "sha256": self.sha256,
            "signature_key_id": self.key_id,
            "signature_valid": self.signature_valid
        })
    }
}

/// Verifies an exact-byte Ed25519-signed release matrix envelope.
/// Signature input is schema_version + LF + key_id + LF + lowercase_sha256 + LF + payload_base64.
/// The payload is hashed and verified before it is parsed. Candidate YAML is not accepted here.
pub fn verify_envelope(envelope_path: &Path, trusted_key_dir: &Path) -> Result<MatrixMetadata> {
    let envelope_bytes = fs::read(envelope_path)
        .with_context(|| format!("read support-matrix envelope {}", envelope_path.display()))?;
    let envelope: Value =
        serde_json::from_slice(&envelope_bytes).context("parse support-matrix envelope JSON")?;

    let schema = required_string(&envelope, "schema_version")?;
    if schema != ENVELOPE_SCHEMA {
        bail!("unsupported support-matrix envelope schema: {schema}");
    }
    let key_id = required_string(&envelope, "key_id")?;
    if key_id.is_empty()
        || !key_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    {
        bail!("invalid support-matrix key_id");
    }
    let payload_b64 = required_string(&envelope, "payload_base64")?;
    let claimed_digest = required_string(&envelope, "payload_sha256")?.to_ascii_lowercase();
    if claimed_digest.len() != 64 || !claimed_digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("invalid support-matrix payload_sha256");
    }
    let payload = STANDARD
        .decode(payload_b64)
        .context("decode support-matrix payload_base64")?;
    let actual_digest = format!("{:x}", Sha256::digest(&payload));
    if actual_digest != claimed_digest {
        bail!("support-matrix payload digest mismatch");
    }

    let key_path = trusted_key_dir.join(format!("{key_id}.pub"));
    let key_text = fs::read_to_string(&key_path).with_context(|| {
        format!(
            "read pinned support-matrix public key {}",
            key_path.display()
        )
    })?;
    let key_bytes = decode_hex_32(key_text.trim()).context("decode pinned Ed25519 public key")?;
    let verifying_key =
        VerifyingKey::from_bytes(&key_bytes).context("parse pinned Ed25519 public key")?;

    let signature_bytes = STANDARD
        .decode(required_string(&envelope, "signature_base64")?)
        .context("decode support-matrix signature")?;
    let signature = Signature::from_slice(&signature_bytes).context("parse Ed25519 signature")?;
    let signed_message = format!("{schema}\n{key_id}\n{claimed_digest}\n{payload_b64}");
    verifying_key
        .verify_strict(signed_message.as_bytes(), &signature)
        .context("support-matrix Ed25519 signature verification failed")?;

    let payload_json: Value =
        serde_json::from_slice(&payload).context("parse signed support-matrix payload")?;
    let payload_schema = required_string(&payload_json, "schema_version")?;
    if payload_schema != PAYLOAD_SCHEMA {
        bail!("unsupported signed support-matrix payload schema: {payload_schema}");
    }
    let payload_schema_json: Value = serde_json::from_str(include_str!(
        "../../../docs/01-architecture/support-matrix-v1.schema.json"
    ))
    .context("parse embedded support-matrix JSON Schema")?;
    let validator = jsonschema::validator_for(&payload_schema_json)
        .context("compile support-matrix JSON Schema")?;
    let payload_errors: Vec<String> = validator
        .iter_errors(&payload_json)
        .map(|e| format!("{}: {}", e.instance_path, e))
        .collect();
    if !payload_errors.is_empty() {
        bail!(
            "signed support-matrix payload failed schema validation: {}",
            payload_errors.join("; ")
        );
    }
    let devices = payload_json
        .get("devices")
        .and_then(Value::as_array)
        .context("signed support matrix devices must be an array")?;
    let mut exact_ids = std::collections::BTreeSet::new();
    for device in devices {
        let identity = [
            required_string(device, "vendor_id")?,
            required_string(device, "device_id")?,
            required_string(device, "subsystem_vendor_id")?,
            required_string(device, "subsystem_device_id")?,
        ]
        .join(":")
        .to_ascii_lowercase();
        if !exact_ids.insert(identity.clone()) {
            bail!("duplicate exact PCI identity in signed support matrix: {identity}");
        }
    }
    let id = required_string(&payload_json, "matrix_id")?.to_owned();
    let version = required_string(&payload_json, "version")?.to_owned();
    let generation = payload_json
        .get("generation")
        .and_then(Value::as_u64)
        .context("support-matrix generation must be a positive integer")?;

    Ok(MatrixMetadata {
        id,
        version,
        generation,
        sha256: actual_digest,
        key_id: key_id.to_owned(),
        signature_valid: true,
        payload: Some(payload_json),
    })
}

/// Enforces monotonic support-matrix generations and durably records the accepted digest.
/// Same generation with a different digest is rejected; older generations are never accepted.
pub fn check_and_persist_generation(matrix: &MatrixMetadata, state_path: &Path) -> Result<()> {
    if !matrix.signature_valid || matrix.generation == 0 {
        bail!("cannot persist an unsigned or generation-zero support matrix");
    }
    let parent = state_path
        .parent()
        .context("anti-rollback state path has no parent")?;
    fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    let lock_path = state_path.with_extension("lock");
    let lock_file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .with_context(|| format!("open support-matrix state lock {}", lock_path.display()))?;
    lock_file
        .lock_exclusive()
        .context("lock support-matrix anti-rollback state")?;

    if state_path.exists() {
        let bytes = fs::read(state_path).context("read support-matrix anti-rollback state")?;
        let state: Value =
            serde_json::from_slice(&bytes).context("parse support-matrix anti-rollback state")?;
        let current_generation = state
            .get("generation")
            .and_then(Value::as_u64)
            .context("anti-rollback state has no valid generation")?;
        let current_digest = required_string(&state, "sha256")?;
        if matrix.generation < current_generation {
            bail!(
                "support-matrix rollback rejected: generation {} is older than accepted {}",
                matrix.generation,
                current_generation
            );
        }
        if matrix.generation == current_generation && matrix.sha256 != current_digest {
            bail!("support-matrix equivocation rejected: same generation has a different digest");
        }
        if matrix.generation == current_generation {
            return Ok(());
        }
    }

    let name = state_path
        .file_name()
        .context("anti-rollback state path has no filename")?
        .to_string_lossy();
    let nonce = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
    let temp = parent.join(format!(".{name}.{}.{nonce}.tmp", std::process::id()));
    let value = json!({"generation": matrix.generation, "sha256": matrix.sha256, "matrix_id": matrix.id, "version": matrix.version});
    let bytes = serde_json::to_vec_pretty(&value)?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .with_context(|| {
            format!(
                "create anti-rollback state temporary file {}",
                temp.display()
            )
        })?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    fs::rename(&temp, state_path)
        .with_context(|| format!("replace anti-rollback state {}", state_path.display()))?;
    if let Ok(dir) = fs::File::open(parent) {
        let _ = dir.sync_all();
    }
    FileExt::unlock(&lock_file).context("unlock support-matrix anti-rollback state")?;
    Ok(())
}

fn required_string<'a>(value: &'a Value, field: &str) -> Result<&'a str> {
    value
        .get(field)
        .and_then(Value::as_str)
        .with_context(|| format!("support-matrix field '{field}' must be a string"))
}

fn decode_hex_32(value: &str) -> Result<[u8; 32]> {
    if value.len() != 64 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("Ed25519 public key must be exactly 64 hexadecimal characters");
    }
    let mut bytes = [0u8; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        let start = index * 2;
        *byte = u8::from_str_radix(&value[start..start + 2], 16)?;
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD;
    use ed25519_dalek::{Signer, SigningKey};
    use tempfile::tempdir;

    #[test]
    fn accepts_valid_signed_matrix_and_extracts_provenance() {
        let dir = tempdir().unwrap();
        let key_dir = dir.path().join("keys");
        fs::create_dir_all(&key_dir).unwrap();
        let signing_key = SigningKey::from_bytes(&[9u8; 32]);
        let key_id = "test-key-01";
        fs::write(
            key_dir.join(format!("{key_id}.pub")),
            hex(&signing_key.verifying_key().to_bytes()),
        )
        .unwrap();

        let payload = br#"{"schema_version":"vrouter.nic-support-matrix/v1","matrix_id":"lab-matrix","version":"1","generation":1,"release_tuple":{"kernel":"6.1","dpdk":"24.11","vpp":"24.10"},"devices":[]}"#;
        let digest = format!("{:x}", Sha256::digest(payload));
        let payload_b64 = STANDARD.encode(payload);
        let signed = format!("{ENVELOPE_SCHEMA}\n{key_id}\n{digest}\n{payload_b64}");
        let signature = signing_key.sign(signed.as_bytes());
        let envelope = json!({
            "schema_version": ENVELOPE_SCHEMA,
            "key_id": key_id,
            "payload_sha256": digest,
            "payload_base64": payload_b64,
            "signature_base64": STANDARD.encode(signature.to_bytes())
        });
        let path = dir.path().join("matrix-envelope.json");
        fs::write(&path, serde_json::to_vec(&envelope).unwrap()).unwrap();

        let metadata = verify_envelope(&path, &key_dir).unwrap();
        assert_eq!(metadata.id, "lab-matrix");
        assert_eq!(metadata.version, "1");
        assert!(metadata.signature_valid);
    }

    #[test]
    fn concurrent_matrix_updates_cannot_roll_back_generation() {
        let dir = tempdir().unwrap();
        let state = dir.path().join("matrix-state.json");
        let old = MatrixMetadata {
            id: "matrix".to_owned(),
            version: "5".to_owned(),
            generation: 5,
            sha256: "5".repeat(64),
            key_id: "key".to_owned(),
            signature_valid: true,
            payload: None,
        };
        let new = MatrixMetadata {
            id: "matrix".to_owned(),
            version: "6".to_owned(),
            generation: 6,
            sha256: "6".repeat(64),
            key_id: "key".to_owned(),
            signature_valid: true,
            payload: None,
        };
        let state_a = state.clone();
        let old_thread = std::thread::spawn(move || check_and_persist_generation(&old, &state_a));
        let state_b = state.clone();
        let new_thread = std::thread::spawn(move || check_and_persist_generation(&new, &state_b));
        let _ = old_thread.join().unwrap();
        let _ = new_thread.join().unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(state).unwrap()).unwrap();
        assert_eq!(saved["generation"], 6);
    }

    #[test]
    fn rejects_duplicate_exact_pci_identities_in_signed_payload() {
        let dir = tempdir().unwrap();
        let key_dir = dir.path().join("keys");
        fs::create_dir_all(&key_dir).unwrap();
        let signing_key = SigningKey::from_bytes(&[3u8; 32]);
        let key_id = "duplicate-test";
        fs::write(
            key_dir.join(format!("{key_id}.pub")),
            hex(&signing_key.verifying_key().to_bytes()),
        )
        .unwrap();
        let device = r#"{"vendor_id":"8086","device_id":"1234","subsystem_vendor_id":"8086","subsystem_device_id":"0001","product_sku":"SKU","firmware_version":"1","kernel_driver":"ice","driver_version":"1","dpdk_pmd":"ice","dpdk_version":"24.11","vpp_version":"24.10","support_status":"unsupported","evidence_refs":["1","2","3","4","5","6","7","8","9","10","11","12","13","14"]}"#;
        let payload = format!(
            r#"{{"schema_version":"vrouter.nic-support-matrix/v1","matrix_id":"lab","version":"1","generation":1,"release_tuple":{{"kernel":"6.1","dpdk":"24.11","vpp":"24.10"}},"devices":[{device},{device}]}}"#
        );
        let payload_b64 = STANDARD.encode(payload.as_bytes());
        let digest = format!("{:x}", Sha256::digest(payload.as_bytes()));
        let signed = format!("{ENVELOPE_SCHEMA}\n{key_id}\n{digest}\n{payload_b64}");
        let signature = signing_key.sign(signed.as_bytes());
        let envelope = json!({
            "schema_version": ENVELOPE_SCHEMA, "key_id": key_id,
            "payload_sha256": digest, "payload_base64": payload_b64,
            "signature_base64": STANDARD.encode(signature.to_bytes())
        });
        let path = dir.path().join("duplicate-envelope.json");
        fs::write(&path, serde_json::to_vec(&envelope).unwrap()).unwrap();
        assert!(verify_envelope(&path, &key_dir).is_err());
    }

    #[test]
    fn rejects_tampered_payload_digest() {
        let dir = tempdir().unwrap();
        let key_dir = dir.path().join("keys");
        fs::create_dir_all(&key_dir).unwrap();
        let path = dir.path().join("bad-envelope.json");
        fs::write(
            &path,
            json!({
                "schema_version": ENVELOPE_SCHEMA,
                "key_id": "missing-key",
                "payload_sha256": "0".repeat(64),
                "payload_base64": STANDARD.encode(b"tampered"),
                "signature_base64": STANDARD.encode([0u8; 64])
            })
            .to_string(),
        )
        .unwrap();
        assert!(verify_envelope(&path, &key_dir).is_err());
    }

    #[test]
    fn anti_rollback_rejects_older_generation_and_same_generation_digest_change() {
        let dir = tempdir().unwrap();
        let state = dir.path().join("matrix-state.json");
        let accepted = MatrixMetadata {
            id: "matrix".to_owned(),
            version: "1".to_owned(),
            generation: 5,
            sha256: "a".repeat(64),
            key_id: "key".to_owned(),
            signature_valid: true,
            payload: None,
        };
        check_and_persist_generation(&accepted, &state).unwrap();

        let older = MatrixMetadata {
            generation: 4,
            ..accepted.clone()
        };
        assert!(check_and_persist_generation(&older, &state).is_err());

        let equivocation = MatrixMetadata {
            sha256: "b".repeat(64),
            ..accepted.clone()
        };
        assert!(check_and_persist_generation(&equivocation, &state).is_err());

        check_and_persist_generation(&accepted, &state).unwrap();
        let newer = MatrixMetadata {
            generation: 6,
            sha256: "c".repeat(64),
            ..accepted
        };
        check_and_persist_generation(&newer, &state).unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(state).unwrap()).unwrap();
        assert_eq!(saved["generation"], 6);
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}
