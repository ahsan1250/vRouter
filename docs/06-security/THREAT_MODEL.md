# Threat Model

> Document ID: VROUTER-SEC-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope and method

STRIDE-based threat model for the vRouter appliance: dataplane, control plane, management plane,
storage, and supply chain. Each threat has an owner, mitigation, and a test in
`SECURITY_TEST_PLAN.md`.

## 2. Assets

| Asset | Impact if compromised |
|---|---|
| Subscriber credentials | Account takeover, billing fraud |
| Subscriber traffic | Privacy breach, lawful intercept concerns |
| Configuration | Network outage, route hijack |
| Routing state | Traffic redirection, blackhole |
| NAT mappings and logs | Privacy breach, compliance failure |
| Audit trail | Loss of non-repudiation |
| Management credentials | Full device compromise |
| Software images | Supply-chain compromise |
| Cryptographic keys | Forgery, decryption |

## 3. Adversaries

| Adversary | Capability | Motivation |
|---|---|---|
| External network attacker | Spoofed packets, scans, protocol fuzzing | Disruption, access |
| Malicious subscriber | Control-plane floods, spoofing, session abuse | Free service, DoS |
| Compromised CPE | Botnet traffic, DHCP/RA attacks | DDoS, lateral movement |
| Insider operator | Legitimate CLI/API access | Data theft, sabotage |
| Supply-chain attacker | Build/dependency compromise | Persistent access |
| DDoS source | Volumetric and protocol floods | Service outage |

## 4. Attack surfaces

| Surface | Exposure | Controls |
|---|---|---|
| Dataplane ports | Internet/access | ACL, uRPF, CoPP, rate limits, parser hardening |
| PPPoE/DHCP/RA | Subscriber L2 | Snooping, option validation, rate limits |
| BGP/OSPF/IS-IS | Peering | MD5/TCP-AO, GTSM, max prefixes, filters |
| RADIUS/CoA | Management network | Shared secret, mTLS, source validation |
| CLI/SSH | Management | RBAC, MFA, key-only auth, rate limit |
| REST/gRPC | Management | TLS, OIDC/mTLS, RBAC, rate limit |
| SNMP | Management | v3 auth/priv, view-based access |
| Database | Local | TLS, least privilege, encryption at rest |
| Log pipeline | Local/remote | TLS, integrity chain, access control |
| Upgrade | Local/remote | Signature, SBOM, A/B rollback |
| Hardware/firmware | Physical | Secure boot, TPM, firmware attestation |

## 5. STRIDE threats

### Spoofing

| ID | Threat | Mitigation | Test |
|---|---|---|---|
| S-01 | Subscriber spoofs source IP | uRPF, DHCP snooping, PPPoE binding | SEC-T-01 |
| S-02 | Rogue DHCP/RA server | Snooping, RA guard | SEC-T-02 |
| S-03 | BGP peer impersonation | TCP-AO/MD5, GTSM, prefix filters | SEC-T-03 |
| S-04 | Management user impersonation | MFA, short-lived tokens, mTLS | SEC-T-04 |
| S-05 | CoA spoofing | Shared secret, source ACL, mTLS | SEC-T-05 |

### Tampering

| ID | Threat | Mitigation | Test |
|---|---|---|---|
| T-01 | Config modification in transit | TLS, signed commit, audit | SEC-T-06 |
| T-02 | Log modification | Hash chain, append-only storage | SEC-T-07 |
| T-03 | Software image tampering | Signature verification, SBOM | SEC-T-08 |
| T-04 | Packet header tampering | Checksum validation, parser bounds | SEC-T-09 |
| T-05 | Database tampering | Least privilege, encryption, audit | SEC-T-10 |

### Repudiation

| ID | Threat | Mitigation | Test |
|---|---|---|---|
| R-01 | Operator denies change | Per-command audit with identity and timestamp | SEC-T-11 |
| R-02 | Subscriber denies session | Accounting and session logs with correlation ID | SEC-T-12 |
| R-03 | NAT allocation disputed | Block logs + time window + integrity | SEC-T-13 |

### Information disclosure

| ID | Threat | Mitigation | Test |
|---|---|---|---|
| I-01 | Credentials in logs | Redaction, schema validation | SEC-T-14 |
| I-02 | Subscriber traffic inspection | No payload capture by default, encryption in transit | SEC-T-15 |
| I-03 | NAT logs exposed | RBAC, encryption at rest, query audit | SEC-T-16 |
| I-04 | Timing side channels | Constant-time comparisons for secrets | SEC-T-17 |
| I-05 | Memory disclosure via crash | Core dumps disabled/encrypted; ASLR | SEC-T-18 |

### Denial of service

| ID | Threat | Mitigation | Test |
|---|---|---|---|
| D-01 | Control-plane flood | CoPP, rate limits, separate queues | SEC-T-19 |
| D-02 | Session table exhaustion | Per-interface/MAC quotas, alarms | SEC-T-20 |
| D-03 | NAT port exhaustion | Per-subscriber block quota, alarms | SEC-T-21 |
| D-04 | BGP update flood | Max prefixes, update rate limit | SEC-T-22 |
| D-05 | Log pipeline flood | Bounded rings, sampling, backpressure | SEC-T-23 |
| D-06 | API request flood | Rate limits, auth, connection caps | SEC-T-24 |

### Elevation of privilege

| ID | Threat | Mitigation | Test |
|---|---|---|---|
| E-01 | CLI command injection | Typed parser, no shell, allowlist | SEC-T-25 |
| E-02 | API path traversal | Schema validation, no filesystem paths | SEC-T-26 |
| E-03 | Rust/C FFI memory corruption | POD-only boundary, ASan, fuzz | SEC-T-27 |
| E-04 | Container escape | No containers for dataplane; seccomp | SEC-T-28 |
| E-05 | Privilege escalation via setuid | No setuid binaries; capabilities only | SEC-T-29 |

## 6. Risk register

| Risk | Likelihood | Impact | Rating | Treatment |
|---|---|---|---|---|
| Dataplane parser RCE | Medium | Critical | High | Fuzz, bounds checks, ASan, code review |
| Config API auth bypass | Low | Critical | High | mTLS, RBAC tests, pen test |
| Supply-chain compromise | Medium | Critical | High | SBOM, signatures, pinned deps, reproducible builds |
| NAT log privacy breach | Medium | High | High | Encryption, RBAC, audit |
| Control-plane DDoS | High | Medium | High | CoPP, rate limits, isolation |
| Insider misuse | Medium | High | High | Least privilege, audit, separation of duties |
| Firmware implant | Low | Critical | Medium | Secure boot, attestation, vendor verification |

## 7. Residual risks

- Physical access to the appliance is out of scope; full-disk encryption and secure boot reduce but do
  not eliminate risk.
- A compromised hypervisor/BMC is out of scope.
- Zero-day vulnerabilities in VPP/DPDK cannot be fully mitigated; patching and SBOM monitoring apply.
- Legal interception requirements are jurisdiction-specific and not designed here.

## 8. Related documents

- `SECURITY_ARCHITECTURE.md`, `TRUST_BOUNDARIES.md`, `SECURITY_TEST_PLAN.md`
- `../07-compliance/AUDIT_ARCHITECTURE.md`
- `../10-decisions/ADR-0019.md`
