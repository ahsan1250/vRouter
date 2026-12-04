#!/usr/bin/env bash
set -euo pipefail

readonly VPP_REPO="https://github.com/FDio/vpp.git"
readonly VPP_COMMIT="4acb320269bc4f3533e35c80afedac38853b2f60"
readonly ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
readonly VPP_SRC="${RUNNER_TEMP:-/tmp}/vpp-${VPP_COMMIT}"

if [[ -e "${VPP_SRC}" ]]; then
  rm -rf "${VPP_SRC}"
fi

git -c init.defaultObjectFormat=sha1 clone --filter=blob:none --no-checkout "${VPP_REPO}" "${VPP_SRC}"
git -C "${VPP_SRC}" checkout --detach "${VPP_COMMIT}"
test "$(git -C "${VPP_SRC}" rev-parse HEAD)" = "${VPP_COMMIT}"

# Copy the out-of-tree plugin into the pinned VPP plugin discovery directory.
install -d "${VPP_SRC}/src/plugins/vrouter_hwcap"
cp -a "${ROOT}/vpp-plugin/hwcap/." "${VPP_SRC}/src/plugins/vrouter_hwcap/"

# VPP builds its own pinned DPDK 26.07 archive; do not use distro libdpdk-dev.
grep -Eq '^dpdk_version[[:space:]]*\?=[[:space:]]*26\.07$' \
  "${VPP_SRC}/build/external/packages/dpdk.mk"
grep -Fq '7141a8b5bad9d7d965483ac0d75317ac0c21dcee1d13d373693c655f9e3fabe6' \
  "${VPP_SRC}/build/external/packages/dpdk.mk"

cd "${VPP_SRC}"
sudo -E make install-dep UNATTENDED=y
make build-release VPP_PLUGINS=hwcap V=1

plugin="$(find build-root -type f -name 'hwcap_plugin.so' -print -quit)"
test -n "${plugin}"
printf 'Pinned VPP plugin build succeeded: %s\n' "${plugin}"
