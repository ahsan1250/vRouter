# NIC Firmware and Link Capability Discovery

> Document ID: VROUTER-AR-011 | Version: 0.1.0-draft | Status: Engineering design for G0 implementation
> Phase: 4 | Last updated: 2026-12-05

## 1. Purpose

Define the read-only Linux kernel interface collection stage between PCI/sysfs inventory and
VPP-owned DPDK runtime inventory. The collector enriches each exact PCI function and physical
netdev port with firmware, driver, link-mode, FEC, module and queue observations.

This document does not certify a NIC, prescribe firmware upgrades, or authorize a device for
forwarding. All currently listed Intel and NVIDIA adapter SKUs remain candidates until the exact
hardware/software/host tuple passes NIC-Q-001..014.

## 2. Ownership and safety boundary

- Rust `vrouter-hwprobe` owns discovery, normalization, source provenance, timeouts and snapshot
  publication.
- Linux ethtool generic netlink and devlink generic netlink are read-only data sources.
- The collector MUST NOT invoke `ethtool`, `devlink`, `lspci`, shell pipelines or vendor utilities.
- The collector MUST NOT issue any SET, FLASH, RELOAD, SPLIT, UNSPLIT, REBIND, RESET, FEC-change,
  autoneg-change, module-write or EEPROM-write operation.
- The C/C++ packet path MUST NOT perform hardware discovery or netlink calls.
- The collector MUST NOT require CAP_NET_ADMIN merely to inventory devices. If a kernel or driver
  denies a read request, preserve the field as unknown and record the reason.
- Every value MUST carry a source and observation timestamp. Unknown is a valid result; guessed
  values are forbidden.

## 3. Identity and join rules

1. Enumerate Linux netdevs from rtnetlink and sysfs.
2. Resolve each netdev's `/sys/class/net/<ifname>/device` canonical target to a PCI BDF.
3. Resolve devlink device and port handles to the same PCI function and physical-port identity.
4. Join all records by exact BDF plus physical-port mapping. Interface names are labels only and
   MUST NOT be used as a stable hardware key.
5. Reject duplicate or ambiguous mappings. Do not merge two physical ports because they share a
   PF or adapter family.
6. A PF without a kernel netdev may still be discovered by PCI; its link and FEC values remain
   unknown until VPP/DPDK runtime reports them.

## 4. EtHTool generic-netlink collection

Use the kernel `ethtool` generic-netlink family and GET/DUMP operations only.

| Dataset | Required observations | Snapshot destination |
|---|---|---|
| Link modes | Supported, advertised and partner modes; speed; duplex; autonegotiation; lanes when exposed | NIC port supported speeds, current speed, duplex, autoneg |
| FEC | Supported FEC modes, configured/current FEC mode, FEC counters where exposed | NIC port supported/current FEC and counters |
| Channels | Current and maximum combined/RX/TX/other channels | NIC and port RX/TX queue counts and maxima |
| Rings | Current and maximum RX/TX descriptor counts | Port ring/descriptor capability extension |
| Features | Hardware-supported, currently enabled and fixed features | Advertised and enabled offload observations; never conflate software features with DPDK offloads |
| Module | Module identifier and non-sensitive vendor/part/revision data where supported | Media type and transceiver part number; serial number and raw EEPROM bytes excluded |

The collector must distinguish:
- `supported`: kernel/driver reports the capability is supported;
- `advertised`: local port currently advertises the mode;
- `partner_advertised`: link partner advertises the mode;
- `active`: mode currently negotiated or configured;
- `unknown`: the kernel, driver, firmware or module does not expose the field.

A speed observed from the kernel netdev is not a DPDK PMD capability. A kernel feature bit is not
automatically a DPDK offload. Runtime DPDK/VPP remains authoritative for PMD queue limits, RSS and
offload masks.

## 5. Devlink generic-netlink collection

Use `devlink` generic-netlink GET/DUMP operations only.

Collect, where the driver exposes them:
- Device handle (bus and device name) and exact PCI BDF association.
- Driver name and reported device identity.
- Version groups: `fixed`, `running`, and `stored`.
- Version keys including firmware, board, bundle, NVM and driver-specific components.
- Physical port flavour, port number, split state and netdev association.

Version policy:
- Preserve the version group and component key. Do not collapse fixed/running/stored into one
  ambiguous `firmware_version`.
- Map the driver's documented firmware component into `firmware_version` only when its semantics
  are unambiguous; otherwise preserve it in a structured component list.
- Do not assume every Intel `ice` device exposes DDP package identity through devlink. If DDP
  package type/version/hash is not directly observable, leave those fields unknown and require the
  release manifest or explicit qualification evidence.
- Do not assume NVIDIA `mlx5` exposes all firmware components through the same keys as Intel.
- Never infer firmware compatibility from PCI device ID or marketing family.

## 6. Provenance model

Every collected value must include:
- `source_kind`: `sysfs`, `ethtool_netlink`, `devlink_netlink`, or `vpp_dpdk`;
- `source_object`: BDF, ifindex/netdev, or devlink device/port handle;
- `attribute`: original kernel attribute or netlink attribute name;
- `observed_at`: RFC3339 timestamp;
- `availability`: `observed`, `unsupported_by_kernel`, `unsupported_by_driver`,
  `permission_denied`, `not_present`, `timeout`, `parse_error`, or `not_applicable`.

The normalized snapshot may expose convenient top-level fields, but must retain the provenance
record for every field used by support-matrix matching. Do not treat an absent field as a wildcard
in the signed matrix.

## 7. Failure handling and resource limits

- Each netlink transaction has a bounded timeout and bounded receive buffer.
- Retry a dump only for transient interruption/overrun, with a strict retry count.
- Treat malformed attributes, duplicate attributes with conflicting values, truncated replies and
  unexpected sequence numbers as collection errors for that dataset.
- A failed ethtool query must not discard valid PCI/sysfs or devlink observations.
- A failed devlink query must not discard valid ethtool or PCI/sysfs observations.
- Snapshot collection is deterministic: sort devices by BDF, ports by physical-port identity and
  component versions by group/key.
- No unbounded EEPROM dump, no raw EEPROM persistence, no serial-number publication and no
  unbounded kernel-provided string allocation.
- A netlink dump interrupted by hotplug must be retried once; if still inconsistent, mark the
  affected inventory incomplete and deny forwarding admission for the affected BDF.

## 8. Compatibility and dependency gate

Before pinning a Rust netlink dependency, CI MUST verify:
1. Workspace MSRV remains Rust 1.82 unless a separate owner-approved decision changes it.
2. The crate supports ethtool FEC/link-mode/channel/ring/module GET operations and devlink
   INFO_GET/device/port dumps needed above.
3. Application code remains safe Rust under the workspace `unsafe_code = "forbid"` lint.
4. The dependency license is compatible with the Apache-2.0 product distribution.
5. Kernel fixtures cover missing families, unsupported commands, malformed attributes, permission
   errors, interrupted dumps and multiple ports on one PF.
6. No dependency silently adds a shell or vendor-tool runtime requirement.

A dependency that cannot satisfy the MSRV or read-only requirements must not be added merely to
accelerate the implementation. The dependency choice and exact versions must be pinned in
`Cargo.lock` and recorded in the implementation specification after CI passes.

## 9. Required tests

- Parse link-mode bitsets, including compact and verbose forms.
- Preserve supported, advertised, partner-advertised and active modes as separate sets.
- Parse FEC capability and active mode without treating unknown as `none`.
- Parse channel/ring maxima independently from current configured values.
- Parse devlink fixed/running/stored versions without overwriting one group with another.
- Map multiple netdevs and physical ports to one PF without BDF ambiguity.
- Verify that unsupported generic-netlink families and commands yield unknown fields, not false
  negative capability claims.
- Verify the collector emits no write operation and does not require privileged mutation rights.
- Validate the resulting host snapshot against `hwcaps-v1.schema.json`.
- Confirm that incomplete firmware/driver tuples remain `unvalidated` and cannot pass admission.

## 10. Implementation order

1. Pin and validate the ethtool/devlink netlink library strategy against the workspace MSRV.
2. Implement the ethtool GET collector and pure parsers with captured-kernel fixtures.
3. Implement devlink INFO_GET and device/port GET/DUMP collector with version-group preservation.
4. Add source provenance and schema fields; update OpenAPI/protobuf only if the canonical model
   changes.
5. Integrate collectors into host preflight without changing the signed-matrix fail-closed rules.
6. Run CI on synthetic fixtures and a real Linux runner; then run the same collector on physical
   Intel and NVIDIA candidate hardware.
7. Keep physical qualification separate: no SKU is promoted until NIC-Q-001..014 evidence is
   reviewed and the exact tuple is signed into the release matrix.

## 11. Related documents

- [HWPROBE Implementation Specification](HWPROBE_IMPLEMENTATION_SPEC.md)
- [NIC Qualification Matrix](NIC_QUALIFICATION_MATRIX.md)
- [Hardware snapshot schema](hwcaps-v1.schema.json)
- [Signed Support-Matrix Envelope](SUPPORT_MATRIX_ENVELOPE.md)
- [VPP/DPDK Release Baseline](VPP_DPDK_RELEASE_BASELINE.md)
