# Trust Boundaries

> Document ID: VROUTER-SEC-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Boundary map

```mermaid
flowchart LR
  subgraph B1["Boundary 1: subscriber network"]
    S[Subscriber frames]
  end
  subgraph B2["Boundary 2: dataplane"]
    V[VPP + plugins]
  end
  subgraph B3["Boundary 3: control plane"]
    C[Rust services]
  end
  subgraph B4["Boundary 4: management"]
    M[CLI / REST / gRPC / SNMP]
  end
  subgraph B5["Boundary 5: external AAA"]
    A[RADIUS / OIDC]
  end
  subgraph B6["Boundary 6: data stores"]
    D[(PG / CH / RP / VM)]
  end
  S -->|untrusted| V
  V -->|punt, rate-limited| C
  C -->|config, read| M
  C -->|auth/acct| A
  C -->|TLS, least privilege| D
```

## 2. Boundary controls

| Boundary | Trust level | Authentication | Authorization | Validation |
|---|---|---|---|---|
| Subscriber to dataplane | Untrusted | PPPoE/DHCP/802.1X per policy | Session policy | Bounds-checked parsers, ACL, uRPF |
| Dataplane to control plane | Semi-trusted | None (kernel/UDS) | Queue class, rate limit | Message schema, length checks |
| Control plane internal | Trusted with identity | UDS peer credentials / mTLS | Service allowlist | Protobuf schema, generation |
| Management to API | Untrusted | OIDC/mTLS/SSH | RBAC | OpenAPI schema, rate limit |
| Control plane to AAA | External | Shared secret / TLS | N/A | Attribute validation |
| Control plane to DB | Internal | TLS client cert | Least privilege role | Parameterized queries |
| Appliance to log store | Internal | TLS | Topic ACL | Schema, dedup |
| Operator to hardware | Physical | BIOS/secure boot | Physical access | Attestation |

## 3. Data crossing boundaries

| Data | From | To | Protection |
|---|---|---|---|
| Subscriber credentials | CPE | Subscriber service | CHAP/PAP over PPP; RADIUS; never logged |
| Subscriber traffic | Access | Dataplane | Forwarded; no payload inspection by default |
| Config changes | Operator | Config service | TLS, signed commit, audit |
| Audit records | Services | PostgreSQL/ClickHouse | TLS, hash chain, append-only role |
| NAT logs | Dataplane | Log collector | Local ring, no network exposure |
| Telemetry | Services | VictoriaMetrics | TLS, aggregation, no PII |
| Certificates | CA | Appliance | TLS, rotation, keystore |
| Firmware | Vendor | NIC | Signature check, support matrix |

## 4. Trust assumptions

1. The physical host and BMC are trusted; a compromised BMC is out of scope.
2. The Linux kernel and VPP/DPDK are trusted code; vulnerabilities are patched, not assumed absent.
3. The management network is separated from subscriber traffic; if not, additional ACLs are required.
4. NTP is authenticated or on a trusted network; time skew is monitored.
5. The operator's OIDC provider is trusted; a compromised IdP can grant access.
6. Database administrators are trusted; audit records protect against application-level tampering, not
   a malicious DBA with root.

## 5. Boundary failure behavior

| Boundary failure | Behavior |
|---|---|
| Subscriber floods control plane | CoPP drops excess, dataplane continues |
| API auth service down | Existing sessions continue; new logins fail closed |
| RADIUS unreachable | New auth fails; existing sessions continue |
| DB unreachable | Config writes fail; forwarding continues |
| Log store unreachable | Spool, then drop-oldest; forwarding continues |
| Certificate expired | Management access fails closed; dataplane continues |
| Integrity check fails | Audit alarm; config commit blocked until resolved |

## 6. Related documents

- `THREAT_MODEL.md`, `SECURITY_ARCHITECTURE.md`, `SECURITY_TEST_PLAN.md`
- `../01-architecture/PROCESS_ARCHITECTURE.md`
