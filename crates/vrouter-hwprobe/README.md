# vrouter-hwprobe

Initial G0 Rust control-plane hardware inventory component.

## Build and test

From the repository root:

    cargo test --workspace --all-targets
    cargo clippy --workspace --all-targets -- -D warnings
    cargo run -p vrouter-hwprobe -- --help

## Host preflight

Install the canonical snapshot schema at /etc/vrouter/hwcaps-v1.schema.json and run:

    vrouter-hwprobe --phase host \
      --schema /etc/vrouter/hwcaps-v1.schema.json \
      --output /run/vrouter/hwcaps-host.json

When a signed release matrix has been provisioned:

    vrouter-hwprobe --phase host \
      --schema /etc/vrouter/hwcaps-v1.schema.json \
      --matrix-envelope /etc/vrouter/hw-support-matrix.json \
      --trusted-key-dir /etc/vrouter/trust \
      --matrix-state /var/lib/vrouter/hw-support-matrix-state.json \
      --output /run/vrouter/hwcaps-host.json

The support matrix is verified by exact payload digest and Ed25519 signature. A monotonic generation
state rejects rollback and same-generation digest substitution. A valid signature is provenance only:
host-only discovery never promotes a NIC to supported. All NICs remain unvalidated until the VPP/DPDK
runtime facts are joined by exact BDF and the complete release tuple is qualified.

## Current implementation boundary

Implemented:
- Linux PCI sysfs enumeration for Ethernet-class functions.
- PCI vendor/device/subsystem identity, BDF, PF/VF relation, NUMA and PCIe max/current link facts.
- CPU socket/core/logical CPU and NUMA memory/hugepage discovery.
- DMI platform identity, block-device inventory and Linux netdev link/speed/port identity.
- JSON Schema validation and atomic snapshot publication.
- Signed matrix envelope SHA-256 + Ed25519 verification, payload schema validation and generation anti-rollback.
- Synthetic sysfs, schema, signature and anti-rollback tests.

Not yet implemented:
- ethtool/devlink generic-netlink capability collection.
- Exact device/firmware/driver/PMD/VPP tuple promotion and restrictions.
- Rust VPP binary API runtime client and host/DPDK reconciliation.
- Forwarding-admission integration, service packaging and systemd startup gate.
- Hardware-in-the-loop NIC-Q-001..014 qualification.

The CLI rejects runtime phase until the version-pinned VPP binary API client is implemented. It never
binds or configures a NIC.
