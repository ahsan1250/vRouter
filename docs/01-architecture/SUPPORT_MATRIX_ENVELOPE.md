# Signed NIC Support-Matrix Envelope

> Document ID: VROUTER-AR-011 | Version: 0.1.0-draft | Status: G0 implementation contract
> Phase: 4 | Last updated: 2026-12-04

## 1. Purpose

The repository NIC candidate YAML is informational and MUST NOT authorize dataplane attachment.
Production qualification consumes a separately provisioned, signed JSON release artifact.

## 2. Envelope format

The UTF-8 JSON envelope contains these required fields:

| Field | Meaning |
|---|---|
| schema_version | vrouter.nic-support-matrix-envelope/v1 |
| key_id | Identifier of a public key pinned in the trusted system image |
| payload_sha256 | Lowercase SHA-256 of the exact decoded payload bytes |
| payload_base64 | Standard Base64 encoding of the exact UTF-8 JSON payload |
| signature_base64 | Standard Base64 encoding of a 64-byte Ed25519 signature |

The signature input is the UTF-8 byte sequence:

    schema_version + LF + key_id + LF + lowercase(payload_sha256) + LF + payload_base64

The signature covers the payload digest and key identifier. The verifier hashes the decoded payload,
compares the digest, verifies the signature against the pinned Ed25519 public key and parses the payload.
No JSON re-serialization or canonicalization is involved.

## 3. Signed payload v1

The payload requires these fields and is validated against [support-matrix-v1.schema.json](support-matrix-v1.schema.json):

    {
      "schema_version": "vrouter.nic-support-matrix/v1",
      "matrix_id": "vrouter-nic-release",
      "version": "1.0.0",
      "generation": 1,
      "release_tuple": {
        "kernel": "exact-release",
        "dpdk": "exact-release",
        "vpp": "exact-release"
      },
      "devices": []
    }

The devices array will carry exact PCI vendor/device/subsystem identity, ordering code, firmware/NVM,
kernel and RDMA driver, DPDK PMD, DPDK/VPP versions, PCIe/NUMA/port-mode constraints, restrictions and
NIC-Q-001..014 evidence references. A row may be promoted only after evidence review. Candidate YAML is
not transformed into this payload automatically.

## 4. Trust and failure rules

- Public keys are installed out-of-band under /etc/vrouter/trust/<key_id>.pub, one 32-byte Ed25519
  public key encoded as 64 hexadecimal characters per file.
- Private signing keys never ship in the appliance or repository.
- Unknown key IDs, malformed keys, digest mismatch, invalid signatures and unsupported schema versions
  reject the envelope; they never downgrade to unsigned operation.
- Missing envelope produces an explicit not-installed provenance record and all NICs remain
  unvalidated.
- A valid signature alone does not qualify a NIC. Exact identity, release tuple, runtime DPDK facts and
  approved qualification evidence are still required.
- The Rust probe persists the highest accepted generation and payload digest; lower generations and same-generation digest changes are rejected. Revocation distribution and key rotation remain release-management requirements.

## 5. Implementation status

Rust vrouter-hwprobe implements exact-byte payload digest verification, Ed25519 signature verification, signed-payload schema validation and monotonic generation anti-rollback with unit tests. It does not yet perform exact device tuple promotion. Until those are
implemented, every discovered NIC remains unvalidated and dataplane admission is denied.
