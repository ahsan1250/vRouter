# Hardware Probe Lab Runbook

> Document ID: VROUTER-IM-008 | Version: 0.1.1 | Status: Draft for review
> Phase: 4 | Last updated: 2026-12-05

## 1. Purpose

Run the read-only `vrouter-hwprobe` on a lab server and collect reproducible evidence for
NIC-Q-001 (identity), NIC-Q-002 (PCIe) and NIC-Q-010 (NUMA). The probe output is **evidence input
only**. It is not a support claim, a qualification record, a performance result or a BOM approval.
Only a reviewed support-matrix row and the complete NIC-Q-001..014 record can change support state.

## 2. Safety boundary

The probe is strictly read-only. It does not bind or unbind a driver, write sysfs, load firmware or
DDP, change FEC/autonegotiation, create VFs, configure queues, reset a NIC or forward packets.
Do not run `dpdk-devbind.py`, `ethtool -K`, `ethtool -s`, `devlink reload` or any write operation
as part of this runbook.

`ethtool -i` and `devlink dev info` are optional supplemental identity collectors. They run through
an argument array and never through `sh -c`, use absolute binary paths (`/usr/sbin/ethtool` and
`/usr/sbin/devlink` by default), clear the environment and set `LC_ALL=C`. Override the paths with
`--ethtool-path` and `--devlink-path`. A missing command is recorded as a reason and does not abort
the probe.

## 3. Prerequisites

- Lab server with the exact adapter, firmware, kernel and driver under test.
- Rust toolchain `1.100.1` from `rust-toolchain.toml`.
- Read access to sysfs/procfs and, for supplemental collectors, the `ethtool` and `devlink`
  binaries.
- A signed support matrix, its hex Ed25519 signature and a trust-key directory. The production
  matrix is a separately signed release artifact; the repository candidate YAML is not trusted.
- A writable sequence-state path. The default is `/var/lib/vrouter/hwprobe/matrix-sequence`; use
  `--state-file` for a lab-specific path. The file stores the last accepted sequence and matrix
  SHA-256; a sequence-only file from an older probe is read and upgraded.
- Clock limitation: the probe uses the host wall clock, so verify NTP/chrony before capture; clock
  skew can make a valid matrix appear expired.

## 4. Build

From the repository root:

```bash
cargo build -p vrouter-hwprobe --release
./target/release/vrouter-hwprobe --version
```

Confirm the pinned compiler:

```bash
rustc --version
# rustc 1.100.1 (...)
```

## 5. Run

### 5.1 Inventory without a matrix

This is the safe first check. The snapshot is `unvalidated` and admission is held.

```bash
./target/release/vrouter-hwprobe probe \
  --sysfs-root / \
  --format text
```

### 5.2 Signed matrix and atomic snapshot

```bash
sudo ./target/release/vrouter-hwprobe probe \
  --sysfs-root / \
  --matrix /etc/vrouter/support-matrix.yaml \
  --signature /etc/vrouter/support-matrix.sig \
  --trust-keys /etc/vrouter/trust-keys \
  --state-file /var/lib/vrouter/hwprobe/matrix-sequence \
  --output /run/vrouter/hwcaps-host.json \
  --format json
```

The matrix and signature must cover the exact YAML bytes. Trust-key files contain a hex-encoded
32-byte Ed25519 public key; the file stem is the key ID. A matrix is rejected if it is expired,
replayed below the persisted sequence, reuses a sequence with a different digest, is duplicated by
complete PCI identity, or if the sequence state cannot be read or written.

### 5.3 Optional rtnetlink enrichment

Add `--netlink` only when the lab kernel exposes the required rtnetlink attributes. It remains
read-only and never changes link state.

## 6. Exit codes

| Code | Meaning |
|---:|---|
| 0 | Probe completed; inspect `admission.held` and reasons in the output |
| 2 | Usage error, including `--matrix` without `--signature` |
| 3 | Matrix invalid, expired, replayed, digest conflict, duplicate identity or sequence-state failure |
| 4 | Inventory or output failure |

Exit code 0 does **not** mean a NIC is supported. Admission can still be held.

## 7. Output

JSON output is the canonical `vrouter.hwcaps/v1` snapshot and includes `admission.held`,
`admission.allowed_bdfs`, `support_status`, per-NIC status and reasons. `--output` uses
temp file + fsync + rename. Text output prints one block per NIC:

```text
NIC 0000:3b:00.0
  identity: 8086:1592 [8086:0002]
  driver: ice
  pcie: gen 4 x16
  numa_node: 0
  link_speed: 100 Gbps
  status: candidate
  reason: candidate row; qualification evidence incomplete
```

No status is hardcoded as `supported`; it comes only from a verified matrix row.

## 8. Evidence to collect

Run the commands as an operator, not as part of the probe. Store raw output, exit codes, timestamps
and SHA-256 hashes.

| Evidence | Command | Maps to |
|---|---|---|
| Probe JSON snapshot | `vrouter-hwprobe probe ... --output hwcaps-host.json` | NIC-Q-001, NIC-Q-002, NIC-Q-010 |
| Probe text summary | `vrouter-hwprobe probe ... --format text` | Review aid |
| PCI identity and topology | `lspci -nnvv -s <BDF>` | NIC-Q-001, NIC-Q-002 |
| Link state and speed | `ip -s link show <ifname>` | NIC-Q-001 |
| Driver/firmware identity | `ethtool -i <ifname>`; `devlink dev info pci/<BDF>` | NIC-Q-001, NIC-Q-004 |
| NUMA topology | `numactl -H`; `/sys/bus/pci/devices/<BDF>/numa_node` | NIC-Q-010 |
| Kernel messages | `dmesg --ctime` around the run | NIC-Q-002, NIC-Q-011 |
| Environment manifest | `uname -a`; `lscpu`; `dmidecode -t system -t baseboard` | Context only |
| File hashes | `sha256sum hwcaps-host.json` and raw logs | Integrity |

Do not include serial numbers, credentials or subscriber data in shared evidence. PCI BDF and model
are sufficient for routine review.

## 9. Acceptance and limits

- Confirm the snapshot schema validates and `admission.held` is present.
- Confirm the NIC identity and NUMA node match the physical slot record.
- Record negotiated PCIe generation/width and any down-training; do not infer from maximum width.
- Attach the evidence to the NIC-Q-001/002/010 record for the exact adapter and host tuple.
- Do not promote the adapter to `supported` from this runbook. That requires the signed matrix row,
  all NIC-Q-001..014 evidence, review and the owner approval recorded in the qualification record.

## 10. Related documents

- [Hardware Probe Implementation Specification](../01-architecture/HWPROBE_IMPLEMENTATION_SPEC.md)
- [NIC Qualification Matrix](../01-architecture/NIC_QUALIFICATION_MATRIX.md)
- [Support matrix JSON Schema](../01-architecture/support-matrix-v1.schema.json)
- [Runtime snapshot JSON Schema](../01-architecture/hwcaps-v1.schema.json)
- [Error Code Registry](../03-interfaces/ERROR_CODE_REGISTRY.md)
