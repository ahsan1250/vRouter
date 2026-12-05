# Repository Memory

## Project

Carrier-grade software-defined vRouter / vBNG / BRAS. Apache-2.0. Documentation-first. The G0 decision
record passed with waivers on 2026-12-05; source code is authorized only for the P0 scope in
"Source authorization" below.

## Current status

- Branch `main`, single initial commit, shallow clone.
- `docs/` contains the reviewed design baseline (100+ Markdown files, 14 protobuf files, 1 OpenAPI file), including exact NIC candidate matrix and Rust hwprobe implementation specification.
- P0 Rust workspace exists: 19 crates, typed protobuf codegen, common/error/ID/time primitives, dataplane trait plus fake, config commit/rollback tests, and phase-A `vrouter-hwprobe` (sysfs/procfs plus opt-in rtnetlink discovery, optional read-only ethtool/devlink identity collectors, signed matrix matching with sequence/expiry/replay/digest-conflict and duplicate-identity rejection, legacy-compatible digest-bound sequence state, interface-name validation and absolute command paths, schema validation, atomic snapshot, `probe` CLI and fail-closed admission). No VPP binary linkage and no packet forwarding.
- `docs/12-validation/` records validation results, the decision register, and technical recommendations.
- Open questions Q-01..Q-18 were reviewed on 2026-12-03 (7 Keep, 9 Revise, 2 Change); a full audit
  expanded the register to Q-01..Q-40. No default is approved except the 2026-12-05 owner decisions. See
  `docs/12-validation/OPEN_QUESTIONS.md` and `docs/12-validation/TECHNICAL_RECOMMENDATIONS.md`.
- Q-08 is approved only as a candidate manifest (2026-12-05); all Intel/NVIDIA SKU rows remain candidate-only and reference adapters are TBD by Platform. See `docs/01-architecture/NIC_QUALIFICATION_MATRIX.md` and `nic-candidate-matrix.yaml`.
- `docs/01-architecture/HWPROBE_IMPLEMENTATION_SPEC.md` defines Rust host/runtime discovery and the read-only C VPP `vrouter-hwcap` plugin. OpenAPI/protobuf include per-port capability and support-matrix provenance fields.
- Contract CI (`.github/workflows/contracts.yml`) validates OpenAPI, all 14 protobuf files, Buf lint/breaking checks, OpenAPI compatibility, the 8-SKU candidate YAML, hwcaps JSON Schema and fail-closed fixture. Run status is reported by CI; do not treat a run ID recorded in a document as current.
- The G0 decision record passed with waivers W-01..W-04 on 2026-12-05. Owner decisions are recorded for
  Q-05, Q-08, Q-10, Q-14, Q-22, Q-23 and Q-24. Q-30 is reclassified from G0/G7 to G7 and remains `OPEN`;
  G0 records the approach only. No other question is approved.

## Layout

```text
docs/00-overview/        vision, scope, requirements, glossary
docs/01-architecture/    system and cross-cutting architecture, exact NIC qualification, hwprobe
docs/02-subsystems/      23 feature designs
docs/03-interfaces/      API/CLI/event contracts + openapi/ + protobuf/
docs/04-dataplane/       packet path, memory, queues, NUMA, lookup, FIB
docs/05-performance/     targets, budgets, benchmarks, scaling
docs/06-security/        threat model, boundaries, test plan
docs/07-compliance/      PTA, CGNAT logging, audit, retention
docs/08-management/      CLI, GUI, SNMP, telemetry
docs/09-testing/         unit, integration, system, performance, failure
docs/10-decisions/       ADR-0001..0026 + index (ADR-0024 proposed; ADR-0025/0026 accepted)
docs/11-implementation/  blueprint, modules, roadmap, risks, traceability, gates
docs/12-validation/      validation, completeness, open questions, technical recommendations
crates/                  P0 Rust workspace (19 crates; see Cargo.toml)
scripts/                 crate graph check
.github/workflows/       contracts.yml and rust.yml
```

## Documentation conventions

- Every document starts with `Document ID`, `Version`, `Status`, `Phase`, `Last updated`.
- IDs: `VROUTER-<AREA>-<NNN>` (e.g., `VROUTER-IF-001`).
- Relative links only; no absolute filesystem paths.
- Mermaid for diagrams; no binary assets required.
- Error codes: `VR-<DOMAIN>-<NNNN>`; every code must exist in
  `docs/03-interfaces/ERROR_CODE_REGISTRY.md`.
- ADRs are immutable once accepted; supersede with a new ADR.
- Requirements use MUST/SHOULD/MAY and have a test mapping.

## Validation commands

```bash
# link + duplicate ID check
python3 - <<'PY'
import os,re,glob,collections
missing=[]; ids=collections.Counter()
for f in glob.glob('docs/**/*.md',recursive=True):
    t=open(f).read()
    for m in re.finditer(r'\[[^\]]*\]\(([^)]+)\)',t):
        p=m.group(1).split('#')[0]
        if p and not p.startswith(('http','mailto:')):
            q=os.path.normpath(os.path.join(os.path.dirname(f),p))
            if not os.path.exists(q): missing.append((f,p))
    ids.update(re.findall(r'Document ID:\s*([A-Z0-9-]+)',t))
print('broken',missing); print('dups',{k:v for k,v in ids.items() if v>1})
PY

# protobuf compile
python3 -m grpc_tools.protoc -I docs/03-interfaces/protobuf \
  --python_out=/tmp/protoout docs/03-interfaces/protobuf/*.proto

# OpenAPI parse
python3 -c "import yaml;d=yaml.safe_load(open('docs/03-interfaces/openapi/vrouter-v1.yaml'));print(len(d['paths']))"

# Rust P0 checks
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 scripts/check_crate_graph.py
cargo deny check
```

## Guardrails

- Do not claim PTA compliance; retention values are legal inputs (see `OPEN_QUESTIONS.md`).
- Do not claim measured performance; targets are unverified.
- Do not add multi-node HA or stateful firewall without a superseding ADR.
- Do not link GPL code into the Apache-2.0 product; FRR is arm's-length only.
- Do not make Redpanda mandatory; ADR-0025 makes the local WAL mandatory and the broker optional.
- Do not assert a minimum hardware configuration before the sizing study.
- Do not assert an exact R640 BOM, PCIe/NUMA map, or DIMM population without validation.
- Do not treat the current pps targets as valid; see `TECHNICAL_RECOMMENDATIONS.md` section 3.2.
- Do not claim 100G per port or 200G aggregate at 64 B without a benchmark record.
- Do not restrict IPv6 to NAT64/DNS64/464XLAT; native dual-stack is core (ADR-0022).
- Do not claim per-flow NAT logging is mandatory or optional before the impact comparison.
- Do not claim Q-30 firmware/driver/DPDK/VPP support or upgrade policy is approved; it is a G7 decision.
- Do not claim a BOM, NIC support, benchmark or sizing result covered by waivers W-01..W-04.
- Do not hardcode any NIC as supported; support state must come from the verified matrix and exact PCI identity. Candidate, unvalidated and unsupported devices remain held.
- Phase B VPP/DPDK runtime joins are not implemented; the `RuntimeCapabilitySource` trait is a boundary only.
- Do not put secrets, credentials, or real subscriber data in docs or examples.
- Keep `docs/README.md`, `TRACEABILITY_MATRIX.md`, and `ADR_INDEX.md` current when adding documents.

## Source authorization (2026-12-05)

The G0 decision record passed with waivers W-01..W-04. Source code is authorized only for the P0 scope:

- Rust workspace skeleton.
- Proto codegen crate.
- Config/validation crate.
- `vrouter-hwprobe`, fail-closed, per `docs/01-architecture/HWPROBE_IMPLEMENTATION_SPEC.md`.

Not authorized:

- VPP/DPDK plugins.
- NIC-specific tuning.
- Dataplane forwarding.
- Any performance, support, compliance or HA claim.

Any expansion beyond this list needs an owner decision and, where the architecture changes, an accepted
ADR.

## Next work

1. Continue only the P0 source scope above. Keep documentation and contracts in the same PR as code.
2. P0 remaining: VPP `vrouter-hwcap` plugin, pre/post BDF join, systemd preflight ordering, and
   boot-to-first-packet evidence. Lab evidence collection is in
   `docs/11-implementation/HWPROBE_LAB_RUNBOOK.md`; probe output is evidence input, not a support claim.
3. Honor waiver expiries: W-02 and W-03 at G1, W-04 at G3, W-01 at G4; Q-30 at G7. A gate cannot pass
   without the artifact or a new owner-approved waiver.
4. Qualify exact candidate NIC SKUs physically before any NIC support claim; capture PCI
   device/subsystem IDs, firmware/NVM/DDP, kernel/RDMA driver, DPDK PMD, VPP tuple, PCIe/NUMA, optics,
   queues and NIC-Q-001..014 evidence. Do not promote candidates by family name.
5. Keep `docs/README.md`, `TRACEABILITY_MATRIX.md` and `ADR_INDEX.md` current when adding documents.
