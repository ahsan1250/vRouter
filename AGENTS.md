# Repository Memory

## Project

Carrier-grade software-defined vRouter / vBNG / BRAS. Apache-2.0. Documentation-first project. The owner explicitly approved G0 on 2026-12-04 for the hardware discovery subsystem only; implementation is isolated on branch `g0/hwprobe-hwcap`. Do not infer approval for unrelated product subsystems.

## Current status

- Branch `main`, single initial commit, shallow clone.
- `docs/` contains the reviewed design baseline (100+ Markdown files, 14 protobuf files, 1 OpenAPI file), including exact NIC candidate matrix and Rust hwprobe implementation specification.
- G0 hardware source has started on `g0/hwprobe-hwcap`: Cargo workspace + `vrouter-hwprobe` host discovery crate, read-only DPDK collector and VPP binary API plugin skeleton. This is not yet a complete product build or runtime qualification.
- `docs/12-validation/` records validation results, the decision register, and technical recommendations.
- Open questions Q-01..Q-18 were reviewed on 2026-12-03 (7 Keep, 9 Revise, 2 Change); a full audit
  expanded the register to Q-01..Q-30. No default is approved. See
  `docs/12-validation/OPEN_QUESTIONS.md` and `docs/12-validation/TECHNICAL_RECOMMENDATIONS.md`.
- Q-08 vendor/speed envelope is owner-confirmed; exact Intel/NVIDIA SKU rows are candidate only in `docs/01-architecture/NIC_QUALIFICATION_MATRIX.md` and `nic-candidate-matrix.yaml`.
- `docs/01-architecture/HWPROBE_IMPLEMENTATION_SPEC.md` defines Rust host/runtime discovery and the read-only C VPP `vrouter-hwcap` plugin. OpenAPI/protobuf include per-port capability and support-matrix provenance fields.
- Contract CI now validates OpenAPI, all 14 protobuf files, Buf lint/breaking checks, OpenAPI compatibility, the 8-SKU candidate YAML, hwcaps JSON Schema and fail-closed fixture. Latest passing contract run 47326006647 validates the expanded CPU/NUMA/per-port/event and support-matrix generation contracts. Hardware probe run 47327051862 passed Rust tests, host discovery smoke test, rustfmt, Clippy and DPDK collector compile. Draft PR #3 is open against main; do not merge without owner request.
- G0 hardware implementation is owner-authorized but its acceptance remains open. Other G0 product gates and blocking decisions in `OPEN_QUESTIONS.md` remain independent; do not mark overall G0 complete.

## Layout

```text
docs/00-overview/        vision, scope, requirements, glossary
docs/01-architecture/    system and cross-cutting architecture, exact NIC qualification, hwprobe
docs/02-subsystems/      18 feature designs
docs/03-interfaces/      API/CLI/event contracts + openapi/ + protobuf/
docs/04-dataplane/       packet path, memory, queues, NUMA, lookup, FIB
docs/05-performance/     targets, budgets, benchmarks, scaling
docs/06-security/        threat model, boundaries, test plan
docs/07-compliance/      PTA, CGNAT logging, audit, retention
docs/08-management/      CLI, GUI, SNMP, telemetry
docs/09-testing/         unit, integration, system, performance, failure
docs/10-decisions/       ADR-0001..0023 + index
docs/11-implementation/  blueprint, modules, roadmap, risks, traceability, gates
docs/12-validation/      validation, completeness, open questions, technical recommendations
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
```

## Guardrails

- Do not claim PTA compliance; retention values are legal inputs (see `OPEN_QUESTIONS.md`).
- Do not claim measured performance; targets are unverified.
- Do not add multi-node HA or stateful firewall without a superseding ADR.
- Do not link GPL code into the Apache-2.0 product; FRR is arm's-length only.
- Do not make Redpanda mandatory; use the broker abstraction and record the G0 decision.
- Do not assert a minimum hardware configuration before the sizing study.
- Do not assert an exact R640 BOM, PCIe/NUMA map, or DIMM population without validation.
- Do not treat the current pps targets as valid; see `TECHNICAL_RECOMMENDATIONS.md` section 3.2.
- Do not claim 100G per port or 200G aggregate at 64 B without a benchmark record.
- Do not restrict IPv6 to NAT64/DNS64/464XLAT; native dual-stack is core (ADR-0022).
- Do not claim per-flow NAT logging is mandatory or optional before the impact comparison.
- Do not put secrets, credentials, or real subscriber data in docs or examples.
- Keep `docs/README.md`, `TRACEABILITY_MATRIX.md`, and `ADR_INDEX.md` current when adding documents.

## Next work

1. Continue hardware implementation on `g0/hwprobe-hwcap`; do not merge to `main` until CI and code review pass.
2. Implement signed release-matrix verification and exact tuple matching; the repository candidate YAML must never authorize attachment.
3. Implement VPP binary API client/runtime reconciliation and systemd startup gating.
4. Qualify exact candidate NIC SKUs physically; capture PCI device/subsystem IDs, firmware/NVM/DDP, kernel/RDMA driver, DPDK PMD, VPP tuple, PCIe/NUMA, optics, queues and NIC-Q-001..014 evidence. Do not promote candidates by family name.
4. Keep documentation and contracts in the same PR as any later code changes.
