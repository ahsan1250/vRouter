# vrouter-hwcap VPP plugin

This plugin is loaded inside the VPP process. It performs read-only DPDK ethdev
queries and exposes a versioned VPP binary API dump. It is not a VLIB packet
graph node and does not configure devices, queues, link state, FEC, offloads or
driver binding.

## Build integration

The engineering baseline is pinned in `docs/01-architecture/VPP_DPDK_RELEASE_BASELINE.md`:
FD.io VPP 26.10 source commit `4acb320269bc4f3533e35c80afedac38853b2f60`, its bundled
DPDK 26.07.0 archive, and rdma-core 64.0. Do not compile against distro DPDK headers.

The reproducible CI entry point is `scripts/ci/build-pinned-vpp-plugin.sh`. It checks out
the exact VPP commit, verifies the DPDK version and SHA-256 declared by VPP's own build
recipe, stages this plugin under `src/plugins`, installs VPP build dependencies, and runs
the VPP release build with only the `hwcap` plugin selected. VPP's `vppapigen` generates
the `hwcap.api_*.h` headers during the build; generated headers are not committed.

The VPP tag is unsigned. The CI build pins the dereferenced source commit and verifies the
DPDK archive checksum, but does not claim a cryptographically verified VPP release signature.

The DPDK collector reports raw capability masks, PCI BDF confidence, link-state/speed-known flags,
queue maxima and explicit unknown current queue counts. Current queue counts require VPP interface
configuration data and are not inferred from maximum queue capability. It only
emits a PCI BDF when DPDK's device name is an exact canonical BDF; representor
suffixes and other device names are preserved separately and are not guessed.

## Current boundary

- DPDK collector: read-only ethdev enumeration in `hwcap_dpdk.c`.
- VPP API: `hwcap_dump`, repeated `hwcap_details`, terminal `hwcap_dump_reply`.
- Rust performs host/runtime BDF join, normalization, support-matrix verification
  and qualification.
- This plugin does not claim that any NIC is qualified.
- VPP/DPDK release pinning and a real VPP SDK build remain acceptance tasks.


## Rust control-plane runtime client

The Rust `vrouter-hwprobe --phase runtime` process calls the narrow
`vrouter-vpp-api-bridge` executable. CI generates the VAPI C binding from the
plugin's versioned API JSON using the same pinned VPP source tree and links it
against that tree's `libvppapiclient`. The bridge performs one dump/detail
request and returns structured runtime facts; Rust owns the timeout, parsing,
schema validation, exact-BDF join, signed-matrix matching and forwarding
admission decision.

This C executable is a control-plane transport adapter only. It is not a
dataplane component and contains no policy decisions. It must be deployed
alongside the exact VPP build against which it was generated.
