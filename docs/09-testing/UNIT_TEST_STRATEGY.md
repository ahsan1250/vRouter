# Unit Test Strategy

> Document ID: VROUTER-TS-001 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Scope

Unit tests cover pure logic, parsers, state machines, data structures, and validation in isolation.
They do not require a NIC, VPP, database, or external server.

## 2. Tooling

| Language | Framework | Coverage | Static analysis |
|---|---|---|---|
| Rust | `cargo test`, `proptest` | `cargo llvm-cov` | `clippy`, `cargo deny` |
| C (VPP plugins) | CTest / VPP test framework | `gcov`/`llvm-cov` | `cppcheck`, compiler warnings |
| Protobuf | `buf lint`, `buf breaking` | N/A | schema checks |
| OpenAPI | `spectral`, `openapi-diff` | N/A | contract lint |
| TypeScript (UI) | Vitest | `c8` | ESLint, `tsc --noEmit` |

## 3. Test categories

| Category | Examples | Required |
|---|---|---|
| Parser | PPPoE, DHCP, RADIUS, BGP, OSPF, IS-IS, IPv6 headers | Yes |
| State machine | PPP FSM, BGP FSM, OSPF FSM, session lifecycle | Yes |
| Validation | Config schema, cross-object rules, route policy | Yes |
| Data structures | Session table, NAT bitmap, FIB trie, timer wheel | Yes |
| Algorithms | Best path, SPF, hash, token bucket, DRR | Yes |
| Error mapping | Error registry, HTTP/gRPC mapping | Yes |
| Serialization | Protobuf round-trip, JSON schema | Yes |

## 4. Testing rules

1. Test real code paths; avoid mocks unless an external boundary cannot be exercised.
2. When a mock is necessary (time, network, hardware), it must be a thin seam with a real
   implementation used in integration tests.
3. No test asserts on log text unless the text is part of the contract.
4. Every bug fix adds a regression test.
5. Property-based tests for parsers and arithmetic (hash, checksum, token buckets).
6. Fuzz targets for every external parser; a crash is a failing test.
7. Tests must be deterministic; time and randomness are injected.

## 5. Coverage targets

| Component | Line coverage | Branch coverage |
|---|---:|---:|
| Control-plane core | >= 80% | >= 70% |
| Protocol parsers | >= 90% | >= 80% |
| Dataplane plugins | >= 70% | >= 60% |
| Config validation | >= 90% | >= 80% |
| Error paths | >= 70% | N/A |

Coverage is a floor, not a goal; untested error paths are treated as defects.

## 6. CI gates

- `cargo test --workspace` passes.
- `cargo clippy -- -D warnings` passes.
- `cargo fmt --check` passes.
- `buf lint` and `buf breaking` pass.
- OpenAPI diff is compatible or explicitly versioned.
- Coverage does not regress by more than 2%.
- Fuzz smoke (60 s per parser) passes.

## 7. Test naming and layout

- Rust: unit tests in-module under `#[cfg(test)]`; integration tests in `tests/`.
- C: `test/` per plugin with CTest registration.
- Fixtures: `tests/fixtures/<protocol>/`.
- Golden files for serialization and CLI output.
- Each test has a stable ID referenced by the traceability matrix.

## 8. Related documents

- `INTEGRATION_TEST_STRATEGY.md`, `SYSTEM_TEST_STRATEGY.md`
- `../11-implementation/TRACEABILITY_MATRIX.md`
