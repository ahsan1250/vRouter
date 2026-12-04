# vrouter-hwcap VPP plugin

This plugin is loaded inside the VPP process. It performs read-only DPDK ethdev
queries and exposes a versioned VPP binary API dump. It is not a VLIB packet
graph node and does not configure devices, queues, link state, FEC, offloads or
driver binding.

## Build integration

Add this directory to the pinned VPP source tree's plugin build using
`add_subdirectory()`, or include it from the product's VPP plugin CMake
integration. The API source is compiled by VPP's `vppapigen`; generated
`hwcap.api_*.h` headers are build outputs and are not committed.

The DPDK collector reports raw capability masks, PCI BDF confidence, link-state/speed-known flags,
queue maxima and explicit unknown current queue counts. Current queue counts require VPP interface
configuration data and are not inferred from maximum queue capability. It only
emits a PCI BDF when DPDK's device name is an exact canonical BDF; representor
suffixes and other device names are preserved separately and are not guessed.

## Current boundary

- DPDK collector: read-only ethdev enumeration in `hwcap_dpdk.c`.
- VPP API: `hwcap_dump`, repeated `hwcap_details`, terminal `hwcap_dump_done`.
- Rust performs host/runtime BDF join, normalization, support-matrix verification
  and qualification.
- This plugin does not claim that any NIC is qualified.
- VPP/DPDK release pinning and a real VPP SDK build remain acceptance tasks.
