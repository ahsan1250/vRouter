# VPP / DPDK Release Baseline

> Document ID: VROUTER-ARCH-026 | Version: 0.1.0-draft | Status: Engineering baseline selected; qualification pending
> Decision date: 2026-12-04

## 1. Decision

Use the FD.io VPP 26.10 source release with the DPDK 26.07.0 version that VPP 26.10 itself pins and builds. Do not replace the embedded DPDK with a separately installed DPDK release.

This is the reproducible engineering baseline for G0 plugin integration. It is **not** a production-certified host/NIC tuple and does not close per-SKU qualification, kernel/RDMA driver, firmware, optics, PCIe/NUMA, or performance evidence.

## 2. Exact source pins

| Component | Pin | Provenance |
|---|---|---|
| VPP | Release tag `v26.10` | FD.io tag object `ecd2ef8dbe91d867e847ccc164baac5dd876a919` |
| VPP source commit | `4acb320269bc4f3533e35c80afedac38853b2f60` | Annotated tag dereference; tag is unsigned, so the commit is pinned but tag signature is not verified |
| DPDK | `26.07.0` | Explicit `dpdk_version ?= 26.07` in VPP's `build/external/packages/dpdk.mk` at the pinned VPP commit |
| DPDK source archive | `dpdk-26.07.tar.xz` | `https://fast.dpdk.org/rel/dpdk-26.07.tar.xz` |
| DPDK archive SHA-256 | `7141a8b5bad9d7d965483ac0d75317ac0c21dcee1d13d373693c655f9e3fabe6` | Exact checksum declared by VPP's pinned `dpdk.mk` |
| rdma-core | `64.0` | VPP 26.10 release notes identify the DPDK bump together with rdma-core 64.0 |

Primary source evidence:
- VPP 26.10 release notes: `https://github.com/FDio/vpp/blob/stable/2610/docs/aboutvpp/releasenotes/v26.10.rst`
- Pinned VPP DPDK build recipe: `https://github.com/FDio/vpp/blob/4acb320269bc4f3533e35c80afedac38853b2f60/build/external/packages/dpdk.mk`
- DPDK 26.07 release announcement: `https://mails.dpdk.org/archives/dev/2026-July/342093.html`
- DPDK release/LTS policy: `https://doc.dpdk.org/guides-26.11/contributing/stable.html`

## 3. Why this pair

VPP 26.10 is a released FD.io version and its release notes explicitly state that it bumps to DPDK 26.07 and rdma-core 64.0. The VPP build recipe pins DPDK 26.07 and provides the archive SHA-256. This gives us a directly evidenced, reproducible pair for compiling and testing the plugin against the actual VPP SDK.

DPDK 26.11.0 is the newer November LTS release, but it is **not** the DPDK version embedded by VPP 26.10. Do not independently substitute DPDK 26.11 into this baseline. Upgrade only when a VPP release and its bundled DPDK version are selected together and the complete plugin/API/NIC regression suite passes.

DPDK 26.07's release announcement says it is ABI-compatible with 25.11 but that no separate 26.07 maintenance branch is planned. That is not a reason to mix DPDK 25.11 or 26.11 libraries with VPP 26.10; use the DPDK source and build configuration selected by VPP.

## 4. Runtime and build rules

1. Build VPP and the out-of-tree `vrouter-hwcap` plugin from the same pinned VPP source tree and SDK artifacts.
2. Never compile the plugin against distro `libdpdk-dev` and then load it into a VPP process using a different embedded DPDK build.
3. Do not load a plugin built against a different VPP minor release or commit unless that exact combination is separately qualified.
4. Record VPP commit, DPDK version and archive hash, rdma-core version, kernel, kernel/RDMA drivers, NIC firmware/NVM/DDP, PMD, PCI identity, PCIe negotiated link, NUMA node, optics, queue and offload configuration in every qualification record.
5. Use only supported/exported VPP APIs. VPP 26.10 release notes warn that VPP 27.02 will enable hidden libvnet symbol visibility by default; out-of-tree plugins must not rely on unexported internal symbols.
6. Treat DPDK 26.07 EAL/I/O virtual address mode behavior as a platform qualification item. Validate IOMMU, VFIO, IOVA mode and each target NIC/driver combination; do not force an IOVA setting globally without hardware evidence.
7. The signed support matrix remains the sole authority for production attachment. A build passing does not promote any NIC from `unvalidated`.

## 5. Patch and upgrade policy

- Review FD.io VPP and DPDK security advisories/CVEs at least monthly and on every release candidate.
- Classify fixes by exploitability, affected component, exposure, and whether they alter ABI/API, PMD behavior, firmware interaction, or packet semantics.
- Apply security fixes in a controlled maintenance branch; never silently replace a pinned dependency in a production image.
- For each patch or minor update, rebuild VPP and all custom plugins from the same source set, regenerate SBOM/provenance, and run the full API, functional, failure, performance and NIC regression suite.
- Rollback must restore the complete prior VPP + DPDK + rdma-core + kernel/driver/firmware image set; partial dataplane dependency rollback is prohibited.
- A new VPP minor release or DPDK major/LTS change requires a new baseline revision and qualification campaign. Emergency backports must be individually recorded and tested.

## 6. Qualification still required

- Build VPP 26.10 from the exact source commit in CI and archive build provenance.
- Integrate `vrouter-hwcap` into the pinned VPP plugin build; compile generated API headers and the C plugin with warnings treated as errors.
- Run plugin load/unload, binary API dump, malformed request, client disconnect, VPP restart and no-NIC tests.
- Implement and test the Rust binary API client and runtime/host inventory reconciliation.
- Validate the DPDK 26.07 IOVA mode and rdma-core 64.0 behavior on the actual target BIOS, IOMMU, kernel and NICs.
- Complete NIC-Q-001..014 for each exact SKU/firmware/driver/optics/PCIe/NUMA tuple before support-matrix promotion.

## 7. Status boundary

Q-30 is resolved for the **engineering build baseline** by this document. Q-08 exact NIC qualification, Q-22 platform BOM, Q-31 exact CPU SKU, Q-38 PCIe/NUMA mapping, physical qualification, and overall G0 acceptance remain open. No throughput, compatibility, or production support claim is made by selecting this pair.
