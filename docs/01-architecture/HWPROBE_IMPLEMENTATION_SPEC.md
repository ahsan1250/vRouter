# Hardware Probe Implementation Specification

> Document ID: VROUTER-AR-010 | Version: 0.3.1 | Status: P0 phase-A hardened; phase-B VPP/DPDK pending
> Phase: 4 | Last updated: 2026-12-05

## 1. Purpose

Define the implementation contract for Rust `vrouter-hwprobe`, which discovers platform, CPU,
memory, PCIe, NIC, driver, firmware and runtime dataplane capabilities. The probe publishes one
versioned, auditable hardware snapshot. It must distinguish facts observed on the running machine
from capabilities advertised by the manufacturer and combinations qualified by vRouter.

This is the design and interface specification. The authorized P0 workspace now contains
`vrouter-hwprobe` phase-A discovery (sysfs/procfs), optional ethtool/devlink collectors, signed
matrix verification with expiry and replay protection, duplicate-identity rejection, schema
validation, atomic snapshot publication, a read-only `probe` CLI and fail-closed admission. The VPP
`vrouter-hwcap` plugin and the pre/post BDF join remain pending; an opt-in rtnetlink collector is
present. See `AGENTS.md` source authorization.

## 2. Ownership and process boundary

| Component | Language | Responsibility |
|---|---|---|
| `vrouter-hwprobe` | Rust | Read-only discovery, normalization, matrix matching, snapshot publication and health |
| `vrouter-hwcap` VPP plugin | C | Read-only DPDK ethdev capability query from the VPP-owned process |
| Control-plane services | Rust | Consume snapshot, enforce startup/commit policy and expose REST/gRPC/CLI |
| Packet fast path | C/C++ | No probing, filesystem access, matrix lookup, JSON parsing or hardware discovery |

The Rust probe must validate every published snapshot against `hwcaps-v1.schema.json` before atomic publication and must pass the synthetic fixture in CI. It must not open a NIC for DPDK EAL probing while VPP owns it. DPDK runtime information
must be queried inside the VPP process through a narrow, versioned plugin/API boundary. The plugin
uses read-only DPDK APIs such as device-info and link-state queries; it must not configure queues,
change offloads, reset devices or alter link state.

The `vrouter-hwcap` plugin is not a packet graph node and is never called per packet. It reports
device capabilities and runtime observations to the Rust control plane over the VPP binary API.
The exact VPP API message is generated from the canonical proto/API definition; no private shared
memory ABI is permitted.

## 3. Discovery lifecycle

### 3.1 Pre-VPP host inventory

The Rust probe reads structured Linux interfaces:

- `/sys/bus/pci/devices/<BDF>`: vendor/device/subsystem IDs, class, NUMA node,
  `current_link_speed`, `current_link_width`, `max_link_speed`, `max_link_width`,
  driver symlink, IOMMU group and PF/VF relationships where exposed.
- `/sys/class/net/<ifname>`: ifindex, device BDF, `dev_port`, `phys_port_name`,
  `phys_switch_id`, MTU and link state where a kernel netdev exists.
- rtnetlink: link identity, state, MTU and interface attributes.
- ethtool generic netlink: supported/advertised/partner link modes, current speed, duplex,
  autonegotiation, FEC, driver/firmware identity and private flags when exposed by the kernel.
- devlink netlink: device/port identity, driver and firmware information where supported.
- Optional phase-A collectors: `ethtool -i <ifname>` and `devlink dev info pci/<bdf>` behind a
  `CommandRunner` argument-array boundary. They use absolute paths (`/usr/sbin/ethtool` and
  `/usr/sbin/devlink` by default, overridable), clear the environment and set `LC_ALL=C`. They
  supply supplemental driver, firmware and NVM identity only. An invalid interface name or a
  missing command yields `None` plus a reason; it never aborts the probe.
- CPU/memory topology: sysfs topology and NUMA maps, cross-checked with CPUID and firmware data.

Structured sysfs, netlink, CPUID and VPP/DPDK APIs remain the preferred sources. The optional
ethtool/devlink collectors are read-only, argument-array invocations with validated interface
names and never use `sh -c`; their output is supplemental identity evidence, not capability or
support evidence. `lspci`, `dmidecode`
and `dpdk-devbind.py` remain operator diagnostics only. Missing fields remain unknown with a source
and reason; they must not be filled from family-name guesses.

### 3.2 VPP/DPDK runtime inventory

After VPP starts, the Rust probe requests a snapshot from the `vrouter-hwcap` plugin over the
versioned VPP binary API. The plugin reports:

- DPDK port/device identity and PCI BDF.
- PMD name and DPDK version/build identity.
- Supported speed capability mask and current link speed/state.
- Maximum and configured RX/TX queue counts.
- Supported and enabled RX/TX offload masks.
- RSS hash/function capabilities.
- MTU limits and descriptor limits exposed by DPDK.
- VPP hardware-interface identity and NUMA association when known.

If a VPP release does not expose a required field through a stable public API, the plugin may use a
documented DPDK API. It must not scrape CLI text. Every reported field has a source and capability
availability flag.

### 3.3 Snapshot and reconciliation

1. **Host preflight mode:** collect PCI/CPU/NUMA/driver/firmware facts and verify the signed release
   support matrix before VPP can claim a forwarding NIC.
2. Atomically write `/run/vrouter/hwcaps-host.json`; this provisional host snapshot is not a
   dataplane-ready state.
3. Start VPP only with the exact preflight-approved BDF allow-list; keep forwarding admission held.
4. **Runtime mode:** query the VPP-owned `vrouter-hwcap` plugin for DPDK/PMD runtime facts.
5. Join host and runtime records by exact PCI BDF and physical-port mapping, never by interface name alone.
6. Validate duplicate/missing BDFs, port mapping ambiguity, stale data and version mismatches.
7. Match each device against exact matrix identity and complete compatibility tuple; assign adapter
   and per-port status plus explicit reasons.
8. Atomically write `/run/vrouter/hwcaps.json` using temp file + fsync + rename, then return the
   final qualified BDF/port allow-list to `vrouter-dp` for forwarding admission.
9. Publish the same final snapshot through the Rust hardware service and telemetry.
10. Re-run on boot, VPP restart, device hotplug/reset, link/firmware/driver change, and explicit
    administrator rescan. A periodic low-frequency reconciliation detects stale observations.

`/run/vrouter/hwcaps-host.json` is the host-only preflight snapshot. `/run/vrouter/hwcaps.json` is
 the final runtime-qualified snapshot; both are runtime-only and regenerated after reboot.
Persistent qualification evidence belongs under the support/evidence store, not in `/run`.

## 4. Hardware snapshot model

Schema name: `vrouter.hwcaps/v1`. The canonical runtime-file schema is
`hwcaps-v1.schema.json`; `hwcaps-v1.example.json` is a synthetic, unvalidated fixture only. The
schema is versioned independently from OpenAPI and protobuf.

Top-level required fields:

- `schema_version`, `probe_version`, `generated_at`, `inventory_generation`.
- Host platform identity and discovery confidence.
- CPU package/socket/core/thread/NUMA topology and CPU flags.
- Memory total, NUMA-local memory and DIMM population where safely discoverable.
- NIC adapter records and physical port records.
- Support-matrix ID, version, SHA-256 digest, signature key ID and signature-verification result.
- Overall support status plus machine-readable reasons.

Each NIC adapter record contains:

- Exact vendor, marketing family, product name and ordering code when discoverable.
- PCI vendor/device/subsystem IDs, BDF, class, PF/VF/SF role, parent PF and IOMMU group.
- PCIe maximum and negotiated generation/width, root complex and NUMA node.
- Kernel driver and version, RDMA driver/rdma-core or MLNX_OFED where applicable.
- DPDK PMD, DPDK build version and VPP build version.
- Binding model: validated Intel VFIO/UIO/kernel profile or NVIDIA MLX5 bifurcated.
- Firmware/NVM/DDP version and DDP package digest where applicable.
- Per-port records, supported/negotiated speeds, media, FEC, queues, RSS and offloads.
- Support state, qualification record ID and a list of reasons/limitations.

### 4.1 Facts versus qualification

The schema must preserve three distinct categories:

1. **Advertised capability:** what the exact manufacturer SKU supports.
2. **Observed capability:** what the running host, link partner, kernel and DPDK/VPP report now.
3. **Qualified capability:** the intersection proven by an approved support-matrix record and test evidence.

A 400G-capable adapter connected at 100G reports advertised 400G capability and observed 100G link
speed. It is not reported as currently operating at 400G. A family-level PMD match cannot promote a
specific PCI ID to supported.

## 5. Support decision algorithm

The production support matrix is a separately signed release artifact. Its signing public key is pinned in the trusted system image; the verifier rejects unknown key IDs, invalid signatures, rollback to a revoked matrix version and digest mismatch. The repository candidate YAML is not trusted for attach decisions. The matrix match key is exact and versioned:

`vendor_id + device_id + subsystem_vendor_id + subsystem_device_id + SKU + firmware/NVM +
kernel/RDMA driver + PMD/DPDK + VPP + host/PCIe constraints + port mode`.

Every signed matrix carries a monotonic `sequence` (`u64`) and `not_after` (RFC 3339). The loader
rejects an invalid timestamp, an expired matrix, a sequence older than the persisted last-accepted
sequence, a reused sequence whose signed bytes have a different SHA-256 digest, and duplicate
complete PCI identity rows (`vendor_id + device_id + subsystem_vendor_id + subsystem_device_id`).
The last-accepted sequence and matrix SHA-256 are persisted atomically with temp file + fsync +
rename. A legacy state file containing only the sequence is accepted for backward compatibility
and upgraded on the next successful load. The CLI defaults to
`/var/lib/vrouter/hwprobe/matrix-sequence` and exposes `--state-file` for lab runs. A state read or
write failure rejects the matrix. If `--trust-keys` is omitted, the matrix is not verified, the
snapshot remains `unvalidated` and forwarding admission is held.

Decision order:

1. Known explicit deny or incompatible tuple -> `unsupported`.
2. Exact supported record and all mandatory runtime constraints satisfied -> `supported`.
3. Exact qualified record with one or more explicit, enforceable restrictions -> `supported_with_limits`.
4. Exact candidate family/SKU but qualification evidence incomplete -> `candidate`.
5. Hardware present but identity or matrix match incomplete -> `unvalidated`.

The dataplane may attach only `supported` devices and `supported_with_limits` devices whose
configured mode satisfies every limit. `candidate`, `unvalidated` and `unsupported` devices
remain unbound to the vRouter dataplane by default. No automatic fallback to a different PMD,
driver binding or reduced feature set is permitted.

The probe is read-only. It never rebinds devices, flashes firmware, loads DDP, changes FEC/autoneg,
creates VFs, configures queues, changes offloads or resets a NIC. The preflight systemd mode must
complete before `vrouter-dp`; the runtime mode starts after VPP exposes its binary API. The VPP
process may be alive while forwarding admission is held. A separate privileged provisioning
workflow may perform those actions after explicit operator approval and audit.

## 6. Driver-specific rules

### Intel

- PMD selection is based on exact PCI ID and the release-pinned DPDK driver table:
  `ixgbe`, `i40e` or `ice`.
- Binding mode is recorded per device; VFIO with IOMMU is the preferred isolated mode only where
  the exact PMD/device supports it.
- ICE records must include kernel `ice` driver, NVM/FW, DDP package type/version/hash and DPDK ICE
  PMD version. E810 DDP package loading is a required compatibility input.
- Never assume E810 and E830 have the same firmware baseline.

### NVIDIA / Mellanox

- `mlx5` uses the supported bifurcated kernel/RDMA driver model.
- Record `mlx5_core`, `mlx5_ib`, rdma-core or MLNX_OFED and firmware versions.
- Do not unbind an MLX5 adapter to `vfio-pci` as a generic step.
- Port speed and breakout mode must come from exact vendor SKU/interface data and runtime link
  observation, not the ConnectX family name.

## 7. API, telemetry and access

- REST: `GET /system/hardware` returns the latest snapshot, schema version, generated time,
  overall status, per-adapter status and per-port observations.
- gRPC: `SystemService.GetHardware` returns the same normalized fields; REST and gRPC must not
  independently calculate support status.
- CLI: `show hardware inventory`, `show hardware nic`, and
  `show hardware nic <pci-bdf> detail`.
- Telemetry: probe health, last successful scan time, inventory generation, stale-snapshot alarm,
  unsupported device count, candidate/unvalidated count, PCIe down-training, link speed mismatch,
  firmware/driver mismatch and queue/offload mismatch.
- Access: inventory may be visible to read-only operator roles; rescan and evidence export require
  an authorized platform-admin role and audit event.
- Do not expose NIC serial numbers or full device identity to unauthenticated endpoints. PCI BDF and
  model are sufficient for routine inventory.

## 8. Failure behavior and error codes

| Condition | Behavior | Error |
|---|---|---|
| PCI inventory unreadable | Snapshot marked incomplete; dataplane preflight fails if NIC identity is required | `VR-HW-1105` |
| Unknown PCI ID | Mark NIC unvalidated; do not attach | `VR-HW-1103` |
| Matrix signature/digest invalid | Reject matrix; retain last-known-good only if policy permits; do not promote new devices | `VR-HW-1106` |
| Matrix expired | Reject matrix; hold admission; record reason in snapshot | `VR-HW-1110` |
| Matrix sequence replayed or rolled back | Reject matrix; keep persisted last-accepted sequence; hold admission | `VR-HW-1111` |
| Duplicate complete PCI identity row | Reject matrix before matching; hold admission | `VR-HW-1112` |
| Sequence state unreadable or unwritable | Reject matrix; do not advance sequence; hold admission | `VR-HW-1113` |
| Reused sequence with a different matrix digest | Reject matrix; keep persisted sequence and digest; hold admission | `VR-HW-1114` |
| Host/DPDK BDF join ambiguous | Mark inventory incomplete; refuse affected device | `VR-HW-1107` |
| Required DPDK runtime data unavailable | Mark runtime state unknown; no production attach | `VR-HW-1108` |
| PCIe link below qualified minimum | Mark limited/unsupported per exact row; alarm | `VR-HW-1202` |
| NUMA node unknown | Do not claim locality; apply row-specific deny/limit | `VR-HW-1203` |
| Stale snapshot | Alarm and fail startup if age exceeds configured policy | `VR-HW-1109` |

The hardware discovery error codes in this table are registered in
`docs/03-interfaces/ERROR_CODE_REGISTRY.md`. Phase A implements the PCI-inventory, unknown-ID,
matrix-signature, expiry, replay, digest-conflict, duplicate-identity, sequence-state, NUMA and
PCIe paths. The
runtime BDF-join, stale-snapshot and DPDK-unavailable paths remain pending with phase B.

## 9. Test plan

### Unit tests (Rust)

- PCI ID normalization, BDF parser and exact support-matrix matching.
- Missing optional sysfs fields, permission errors, malformed values and hot-unplug races.
- PF/VF/SF and multi-port adapter-to-port joins.
- Intel VFIO/UIO and NVIDIA bifurcated binding classification.
- Unknown PCI IDs and partial version tuples never become supported.
- Matrix signature/digest failure, expiry, replayed/rolled-back sequence, reused sequence with a
  different digest, legacy sequence-only state, duplicate PCI identity and unreadable/unwritable
  sequence state.
- Missing trust keys leave status `unvalidated` and admission held.
- Atomic sequence-state and snapshot writes, crash during write and schema-version rejection.
- ethtool/devlink fixture parsers, invalid interface names, absolute command paths, clean
  `LC_ALL=C` environment and missing-command behavior returning `None` plus a reason.
- CLI exit codes, JSON/text output and atomic `--output` publication.
- Deterministic output independent of directory enumeration order.

### Integration tests

- Intel X520/XXV710/XL710/E810/E830 candidate devices on their matching PMDs.
- NVIDIA ConnectX candidates through `mlx5` with kernel/RDMA stack retained.
- VPP plugin reports same BDF/port identity as sysfs.
- VPP restart and device reset rebuild the same inventory generation safely.
- Link flap, cable removal, FEC mismatch and PCIe down-training change observed state without
  changing advertised SKU capabilities.
- Unsupported/candidate NIC does not get attached to forwarding.

### Hardware acceptance

Run the complete [NIC Qualification Matrix](NIC_QUALIFICATION_MATRIX.md) tests NIC-Q-001..014.
Store raw logs, machine-readable results, environment manifest and SHA-256 hashes for each run.

## 10. Implementation sequence after G0

1. **Done (P0):** create Rust workspace and `vrouter-hwprobe` crate with typed model and schema tests.
2. **Done (P0):** PCI/sysfs discovery and opt-in rtnetlink link enrichment are implemented without shell parsing.
3. **Done (P0):** read-only ethtool/devlink collectors with explicit field provenance, absolute
   binary paths and a clean `LC_ALL=C` environment; structured netlink remains the preferred source.
4. **Pending:** versioned `vrouter-hwcap` VPP plugin using DPDK ethdev info APIs.
5. **Done (P0):** signed support-matrix loader, sequence/expiry/replay/digest/duplicate checks,
   legacy-compatible sequence state, exact-match engine and deterministic status calculation.
6. **Partial (P0):** atomic JSON snapshot and read-only `probe` CLI are implemented; service API and
   REST/gRPC integration are pending.
7. **Pending:** VM fixtures and hardware-in-the-loop CI stages. Sysfs fixture tests exist.
8. **Pending:** qualify each exact SKU/tuple; promote only with reviewed evidence.

## 11. Related documents

- [Hardware Abstraction](HARDWARE_ABSTRACTION.md)
- [NIC Qualification Matrix](NIC_QUALIFICATION_MATRIX.md)
- [Machine-readable candidate inventory](nic-candidate-matrix.yaml)
- [Support matrix JSON Schema](support-matrix-v1.schema.json)
- [Runtime snapshot JSON Schema](hwcaps-v1.schema.json)
- [Synthetic schema fixture](hwcaps-v1.example.json)
- [HW probe lab runbook](../11-implementation/HWPROBE_LAB_RUNBOOK.md)
- [OpenAPI](../03-interfaces/openapi/vrouter-v1.yaml)
- [Protobuf system contract](../03-interfaces/protobuf/system.proto)
- [Acceptance Gates](../11-implementation/ACCEPTANCE_GATES.md)
- [Open Questions](../12-validation/OPEN_QUESTIONS.md)
