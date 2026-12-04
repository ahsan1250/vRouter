use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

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
    let envelope: Value = serde_json::from_slice(&envelope_bytes).context("parse support-matrix envelope JSON")?;

    let schema = required_string(&envelope, "schema_version")?;
    if schema != ENVELOPE_SCHEMA {
        bail!("unsupported support-matrix envelope schema: {schema}");
    }
    let key_id = required_string(&envelope, "key_id")?;
    if key_id.is_empty() || !key_id.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) {
        bail!("invalid support-matrix key_id");
    }
    let payload_b64 = required_string(&envelope, "payload_base64")?;
    let claimed_digest = required_string(&envelope, "payload_sha256")?.to_ascii_lowercase();
    if claimed_digest.len() != 64 || !claimed_digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("invalid support-matrix payload_sha256");
    }
    let payload = STANDARD.decode(payload_b64).context("decode support-matrix payload_base64")?;
    let actual_digest = format!("{:x}", Sha256::digest(&payload));
    if actual_digest != claimed_digest {
        bail!("support-matrix payload digest mismatch");
    }

    let key_path = trusted_key_dir.join(format!("{key_id}.pub"));
    let key_text = fs::read_to_string(&key_path)
        .with_context(|| format!("read pinned support-matrix public key {}", key_path.display()))?;
    let key_bytes = decode_hex_32(key_text.trim()).context("decode pinned Ed25519 public key")?;
    let verifying_key = VerifyingKey::from_bytes(&key_bytes).context("parse pinned Ed25519 public key")?;

    let signature_bytes = STANDARD.decode(required_string(&envelope, "signature_base64")?)
        .context("decode support-matrix signature")?;
    let signature = Signature::from_slice(&signature_bytes).context("parse Ed25519 signature")?;
    let signed_message = format!("{schema}\n{key_id}\n{claimed_digest}\n{payload_b64}");
    verifying_key.verify(signed_message.as_bytes(), &signature)
        .context("support-matrix Ed25519 signature verification failed")?;

    let payload_json: Value = serde_json::from_slice(&payload).context("parse signed support-matrix payload")?;
    let payload_schema = required_string(&payload_json, "schema_version")?;
    if payload_schema != PAYLOAD_SCHEMA {
        bail!("unsupported signed support-matrix payload schema: {payload_schema}");
    }
    let payload_schema_json: Value = serde_json::from_str(include_str!("../../../docs/01-architecture/support-matrix-v1.schema.json"))
        .context("parse embedded support-matrix JSON Schema")?;
    let validator = jsonschema::validator_for(&payload_schema_json).context("compile support-matrix JSON Schema")?;
    let payload_errors: Vec<String> = validator.iter_errors(&payload_json)
        .map(|e| format!("{}: {}", e.instance_path, e)).collect();
    if !payload_errors.is_empty() {
        bail!("signed support-matrix payload failed schema validation: {}", payload_errors.join("; "));
    }
    let id = required_string(&payload_json, "matrix_id")?.to_owned();
    let version = required_string(&payload_json, "version")?.to_owned();
    let generation = payload_json.get("generation").and_then(Value::as_u64)
        .context("support-matrix generation must be a positive integer")?;

    Ok(MatrixMetadata {
        id,
        version,
        generation,
        sha256: actual_digest,
        key_id: key_id.to_owned(),
        signature_valid: true,
    })
}

fn required_string<'a>(value: &'a Value, field: &str) -> Result<&'a str> {
    value.get(field).and_then(Value::as_str)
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
        fs::write(key_dir.join(format!("{key_id}.pub")), hex(&signing_key.verifying_key().to_bytes())).unwrap();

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
    fn rejects_tampered_payload_digest() {
        let dir = tempdir().unwrap();
        let key_dir = dir.path().join("keys");
        fs::create_dir_all(&key_dir).unwrap();
        let path = dir.path().join("bad-envelope.json");
        fs::write(&path, json!({
            "schema_version": ENVELOPE_SCHEMA,
            "key_id": "missing-key",
            "payload_sha256": "0".repeat(64),
            "payload_base64": STANDARD.encode(b"tampered"),
            "signature_base64": STANDARD.encode([0u8; 64])
        }).to_string()).unwrap();
        assert!(verify_envelope(&path, &key_dir).is_err());
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}
