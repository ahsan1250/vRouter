# Security Architecture

> Document ID: VROUTER-SEC-002 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Security principles

1. **Least privilege:** each process has only the capabilities it needs.
2. **Defense in depth:** ACLs, CoPP, RBAC, TLS, seccomp, and audit are independent layers.
3. **Fail closed:** invalid configuration or authentication fails without opening access.
4. **No secrets in logs or images:** secrets come from a keystore, never source.
5. **Verifiable integrity:** images, configs, and audit records are signed or hash-chained.
6. **Memory safety at the boundary:** Rust for control plane; narrow, audited C ABI; fuzzed parsers.

## 2. Zones and trust boundaries

```mermaid
flowchart TB
  subgraph Untrusted["Untrusted"]
    NET[Internet / access network]
  end
  subgraph DMZ["Management network"]
    OPS[Operator workstation]
    AAA[RADIUS / OIDC]
    NMS[SNMP / telemetry]
  end
  subgraph Appliance["Appliance"]
    subgraph DP["Dataplane - root"]
      VPP[VPP + plugins]
    end
    subgraph CP["Control plane - unprivileged"]
      API[API gateway]
      SVC[config/routing/subscriber/policy]
      LOG[log collector]
    end
    subgraph Data["Data"]
      PG[(PostgreSQL)]
      CH[(ClickHouse)]
      RP[(Broker)]
    end
  end
  NET -->|data ports| VPP
  OPS -->|TLS 1.3| API
  AAA <-->|RADIUS/TLS| SVC
  NMS -->|SNMPv3| CP
  API --> SVC
  SVC --> DP
  SVC --> PG
  LOG --> RP --> CH
```

Boundaries:

| Boundary | Control |
|---|---|
| Network to dataplane | ACL, uRPF, CoPP, parser hardening |
| Management to API | TLS 1.3, OIDC/mTLS, RBAC, rate limit |
| API to services | UDS permissions, gRPC, peer credential |
| Services to dataplane | DPI, no direct VPP access, generation checks |
| Appliance to external AAA | RADIUS shared secret, optional TLS |
| Appliance to log store | TLS, integrity chain |
| Operator to config | Signed commit, audit, four-eyes option |

## 3. Authentication and authorization

| Subject | Method | Authorization |
|---|---|---|
| Human operator | OIDC/SSO or local user with MFA | RBAC roles |
| API client | mTLS or OAuth2 client credentials | Scopes + RBAC |
| CLI user | SSH key + local auth | RBAC roles |
| Service | mTLS or UDS peer credential | Service identity allowlist |
| SNMP manager | SNMPv3 authPriv | View-based access |
| RADIUS client | Shared secret + source ACL | N/A |

Roles (baseline):

| Role | Permissions |
|---|---|
| `viewer` | Read-only show/GET |
| `operator` | Viewer + session disconnect, CoA, clear counters |
| `engineer` | Operator + config candidate edit, commit (non-security) |
| `admin` | All config including security, user management |
| `auditor` | Read audit/logs, no config |

Separation of duties: `admin` cannot delete audit records; `auditor` cannot change config. Optional
four-eyes approval for security-relevant commits.

## 4. Transport security

- TLS 1.3 only for HTTPS/gRPC; TLS 1.2 disabled unless explicitly required with strong ciphers.
- Certificates from an internal CA; rotation supported without restart.
- SSH: key-based only, no root login, modern ciphers, rate-limited.
- SNMPv3 authPriv (SHA-2/AES); v2c disabled by default.
- RADIUS: shared secret; RADIUS/TLS where configured.
- Database: TLS with client certificates; loopback-only binding by default.

## 5. Secrets management

| Secret | Storage | Rotation |
|---|---|---|
| TLS keys | Encrypted keystore (TPM-backed if available) | 90 days or on compromise |
| RADIUS shared secrets | Encrypted keystore | On change |
| Database passwords | Keystore, injected at start | 90 days |
| API tokens | Hashed at rest, short TTL | Per policy |
| User passwords | Argon2id hash | On policy |
| SNMPv3 keys | Keystore | On change |

No secret is written to logs, telemetry, config exports, or crash dumps. Config export redacts secrets.

### 5.1 Key management

| Key class | Storage | Rotation | Recovery |
|---|---|---|---|
| TLS server/client keys | TPM-backed keystore or encrypted file | 90 days or on compromise | Restore from sealed backup; revoke old cert |
| RADIUS shared secrets | Encrypted keystore | On change, at least annually | Re-enter from source of truth |
| Database credentials | Keystore, injected at start | 90 days | Rotate via dual-credential window |
| Backup encryption keys | Keystore, separate from backup media | 180 days | Key escrow with dual control |
| Audit signing keys | Keystore, HSM preferred | 1 year | Verify old signatures with archived public key |
| SNMPv3 keys | Keystore | On change | Re-provision user |

Rules:

- Keys are generated on the appliance, never shipped in an image.
- Private keys are never exported in plaintext; backup export uses a wrapped key.
- Rotation is a documented operation with an audit record and a rollback path.
- Key deletion follows the retention policy and legal hold.
- A missing or corrupt key fails closed with an alarm, not a silent fallback to plaintext.

### 5.2 Backup encryption

- Backups are encrypted before leaving the appliance.
- The backup key is wrapped by the keystore key; the media never holds the unwrapped key.
- Restore verifies the manifest and the key identity before writing.
- A restore drill is part of the monthly verification; an untested backup is not counted as available.

## 6. Process hardening

- `vrouter-dp`: minimal seccomp, no shell, no dynamic loading after init, VFIO only.
- Rust services: `NoNewPrivileges`, `ProtectSystem=strict`, `PrivateTmp`, `RestrictAddressFamilies`,
  `SystemCallFilter=@system-service`, memory limits.
- ASLR enabled; core dumps disabled or encrypted.
- Stack protector, FORTIFY, RELRO for C/C++ components.
- Rust: `unsafe` forbidden by default in control-plane crates; audited exceptions with safety comments.
- Panic strategy: `abort` at FFI boundary; no unwinding across C.

## 7. Parser and protocol hardening

- All packet parsers use bounds-checked accessors; no pointer arithmetic without length checks.
- IPv6 extension-header chain limited (default 8 headers); hop-by-hop/routing headers filtered.
- PPPoE/DHCP/RADIUS/SNMP parsers fuzzed with libFuzzer/AFL++.
- RADIUS attribute length validated; no integer overflow.
- BGP/OSPF/IS-IS NLRI/LSA length validated; max prefixes/LSPs enforced.
- JSON/protobuf input validated against schema; unknown fields rejected or ignored per contract.

## 8. Control-plane protection

- CoPP classes with policers (see `../02-subsystems/ACL_SECURITY.md`).
- Separate high-priority queue for BFD/LACP.
- API rate limits per user/IP; connection caps.
- Login rate limiting and lockout.
- Max sessions per interface/MAC; max prefixes per peer; max LSPs per instance.
- Watchdog for stuck services; restart budget.

## 9. Supply chain

- Pinned dependency versions and lockfiles.
- SBOM (SPDX/CycloneDX) per release.
- `cargo audit`, `cargo deny`, OSV scanning in CI.
- Signed images and packages; reproducible build where feasible.
- VPP/DPDK patches tracked with CVE monitoring.
- No unverified binary blobs except NIC firmware from vendor.

## 10. Audit and monitoring

- Every configuration change, login, privilege change, and security event is audited.
- Audit records include actor, source, action, object, before/after hash, timestamp, result.
- Hash chain with periodic anchoring; verification API.
- Security alarms: failed logins, CoA from unknown source, ACL deny spike, config rollback, integrity
  failure, unexpected process restart.

## 11. Secure boot and firmware

- UEFI Secure Boot with vendor keys; custom keys only with owner approval.
- TPM 2.0 measured boot where available; attestation report at boot.
- NIC firmware version checked against the support matrix; unsigned firmware rejected.
- BIOS password and boot order protected; physical access controls are site responsibility.

## 12. Related documents

- `THREAT_MODEL.md`, `TRUST_BOUNDARIES.md`, `SECURITY_TEST_PLAN.md`
- `../01-architecture/PROCESS_ARCHITECTURE.md`
- `../10-decisions/ADR-0019.md`
