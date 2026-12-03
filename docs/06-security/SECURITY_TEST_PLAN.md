# Security Test Plan

> Document ID: VROUTER-SEC-004 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

Verification of the controls in `SECURITY_ARCHITECTURE.md` and the threats in `THREAT_MODEL.md`. Tests
are automated where possible and run in CI or a dedicated security lab.

## 2. Test matrix

| ID | Threat | Test | Tool | Pass criterion |
|---|---|---|---|---|
| SEC-T-01 | S-01 spoofing | Send packets with forged source from subscriber port | Scapy/TRex | Dropped by uRPF/session binding; counter increments |
| SEC-T-02 | S-02 rogue DHCP/RA | Start rogue server on access port | Scapy | Messages dropped; alarm; no lease change |
| SEC-T-03 | S-03 BGP impersonation | Connect with wrong TCP-AO/MD5 | BGP tester | Session rejected; log |
| SEC-T-04 | S-04 user impersonation | Replay/steal token; wrong MFA | API tests | Rejected; audit |
| SEC-T-05 | S-05 CoA spoofing | Send CoA from unknown host | Scapy | Rejected; audit; rate-limited |
| SEC-T-06 | T-01 config tamper | Modify config in transit | MITM proxy | TLS rejects; commit fails |
| SEC-T-07 | T-02 log tamper | Alter a ClickHouse row | SQL | Hash-chain verification fails; alarm |
| SEC-T-08 | T-03 image tamper | Modify image byte | Signature check | Boot/upgrade refused |
| SEC-T-09 | T-04 header tamper | Fuzz malformed headers | libFuzzer/AFL++ | No crash; drop counted |
| SEC-T-10 | T-05 DB tamper | Change config row directly | SQL | Audit detects; reconciliation alarm |
| SEC-T-11 | R-01 deny change | Perform commit, inspect audit | API | Actor, time, object, before/after present |
| SEC-T-12 | R-02 deny session | Login/logout, query logs | API | Session and accounting records correlate |
| SEC-T-13 | R-03 NAT dispute | Resolve outside tuple at time T | API | Returns correct subscriber |
| SEC-T-14 | I-01 credential leak | Search logs/telemetry | grep/schema | No password/secret fields |
| SEC-T-15 | I-02 traffic inspection | Verify no payload capture | Code review/pcap | No payload stored by default |
| SEC-T-16 | I-03 log exposure | Query logs as viewer | API | Denied; audit |
| SEC-T-17 | I-04 timing | Measure secret comparison | Benchmark | Constant-time for auth paths |
| SEC-T-18 | I-05 crash disclosure | Force crash, inspect core | gdb | Core disabled/encrypted; no secrets |
| SEC-T-19 | D-01 CP flood | 1 Mpps control traffic | TRex | Routing/API responsive; CoPP drops |
| SEC-T-20 | D-02 session exhaustion | Open sessions to limit | Script | New rejected at quota; existing stable |
| SEC-T-21 | D-03 NAT exhaustion | Exhaust PBA pool | Script | Alarm; defined drop; existing flows |
| SEC-T-22 | D-04 BGP flood | Send 1M prefixes | BGP tester | Max-prefix shutdown; alarm |
| SEC-T-23 | D-05 log flood | 500K events/s | Generator | Bounded memory; drop-oldest; forwarding |
| SEC-T-24 | D-06 API flood | 10K req/s | hey/k6 | 429; service responsive |
| SEC-T-25 | E-01 CLI injection | Inject `;`, `&#124;`, `$()` | CLI tests | Rejected as invalid token; no shell |
| SEC-T-26 | E-02 path traversal | `../` in API fields | API tests | Rejected by schema |
| SEC-T-27 | E-03 FFI corruption | Fuzz DPI boundary | cargo-fuzz/ASan | No memory error |
| SEC-T-28 | E-04 container escape | N/A for dataplane; test mgmt container | CIS benchmark | No privileged container |
| SEC-T-29 | E-05 setuid | Enumerate setuid binaries | `find` | None in appliance image |

## 3. Fuzzing targets

| Target | Corpus | Duration per release |
|---|---|---|
| PPPoE/PPP parser | Valid + malformed frames | 24 CPU-hours |
| DHCPv4/v6 parser | Options, malformed lengths | 24 CPU-hours |
| RADIUS parser | Attributes, lengths, authenticators | 24 CPU-hours |
| BGP/OSPF/IS-IS parsers | NLRI/LSA/PDU variants | 48 CPU-hours |
| SNMP parser | BER variants | 12 CPU-hours |
| JSON/protobuf API | Schema-valid and invalid | 12 CPU-hours |
| DPI boundary | Serialized objects | 24 CPU-hours |

## 4. Penetration testing

Before release:

- external network penetration test against dataplane and management;
- authenticated API/CLI test with each role;
- privilege escalation attempt from `viewer` to `admin`;
- log tampering and audit bypass attempt;
- supply-chain review of dependencies and build pipeline.

Critical or high findings block release. Medium findings require an approved mitigation plan.

## 5. Compliance checks

| Check | Tool | Frequency |
|---|---|---|
| Dependency CVEs | cargo audit, OSV, Trivy | Every build |
| License compatibility | cargo deny, FOSSA | Every release |
| SBOM completeness | Syft/CycloneDX | Every release |
| Image signing | Cosign/OpenSSL | Every release |
| CIS benchmark | OpenSCAP | Every release |
| Secret scanning | gitleaks | Every commit |
| Static analysis | clippy, cppcheck, CodeQL | Every commit |
| Unsafe audit | cargo-geiger + manual | Every release |

## 6. Reporting

- Findings recorded with severity (CVSS), affected component, reproduction, and fix.
- Security test report attached to the release gate.
- No release with an open critical/high finding.
- Residual risks documented and accepted by the owner.

## 7. Related documents

- `THREAT_MODEL.md`, `SECURITY_ARCHITECTURE.md`, `TRUST_BOUNDARIES.md`
- `../09-testing/SYSTEM_TEST_STRATEGY.md`
