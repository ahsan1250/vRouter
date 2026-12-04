# Hardware admission deployment

These are deployment templates for the scoped G0 hardware-probe subsystem. They are not a
complete vRouter package and must be reviewed against the target distribution's VPP systemd
unit name, filesystem layout and security policy before installation.

## Required order

1. Install the exact pinned VPP build, `hwcap_plugin.so`, and the matching
   `vrouter-vpp-api-bridge` built from that same VPP source/SDK.
2. Install the signed support-matrix envelope and pinned Ed25519 public key under
   `/etc/vrouter/trust`. Never use the repository candidate YAML as a production matrix.
3. Populate `/etc/vrouter/forwarding-bdfs.conf` with the exact PCI BDFs intended for forwarding.
   Do not include management-only NICs unless they are explicitly intended to carry data traffic.
4. Configure VPP DPDK device selection with exactly the same BDF list. Do not allow implicit
   discovery/attachment of every PCI Ethernet device. The deployment packaging must validate
   that the VPP `dpdk { dev ... }` list equals the operator allow-list.
5. Keep every forwarding interface administratively DOWN in VPP startup configuration.
   VPP may initialize and expose the API while forwarding admission remains held.
6. Enable the host preflight unit before VPP, then run runtime reconciliation after VPP starts.
   `vrouter-dp.service` is ordered after the runtime reconciliation and runs the
   `admission-check` command in `ExecStartPre`.
7. The Rust dp-agent may enable forwarding interfaces only after the admission check succeeds.
   A denied/stale/invalid snapshot must fail service startup; no fallback or automatic interface-up
   is allowed.

## Important safety boundary

The hwcap plugin and VAPI bridge are read-only inventory components. They do not themselves
shut down VPP interfaces or block packet forwarding. Fail-closed operation depends on the
deployment invariant that forwarding interfaces remain admin-down until the Rust dp-agent has
passed `--phase admission-check` and then deliberately applies the approved configuration.
Do not deploy the systemd drop-ins with a VPP startup configuration that brings forwarding
interfaces UP automatically.

The runtime admission snapshot is root-owned, non-group/world-writable, schema-validated, signed
matrix-backed, BDF-exact and freshness-checked. The default maximum age is 30 seconds. If the
runtime service is restarted, the admission check must be rerun before the dp-agent can apply
forwarding state.
