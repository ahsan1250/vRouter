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

# Generate the version-matched VAPI C binding and build the narrow transport bridge.
# Rust owns lifecycle, policy, validation and reconciliation; this C executable only
# performs the VPP binary API request using the pinned VPP VAPI client library.
readonly GEN_DIR="${VPP_SRC}/build-root/vrouter-vapi-generated"
mkdir -p "${GEN_DIR}"
api_json="$(find "${VPP_SRC}/build-root" -type f -name 'hwcap.api.json' -print -quit)"
test -n "${api_json}"
python3 "${VPP_SRC}/src/vpp-api/vapi/vapi_c_gen.py" --prefix "${GEN_DIR}" "${api_json}"

vapi_lib="$(find "${VPP_SRC}/build-root" -type f -name 'libvppapiclient.so' -print -quit)"
test -n "${vapi_lib}"
vapi_lib_dir="$(dirname "${vapi_lib}")"
install -d "${VPP_SRC}/build-root/bin"
cc -std=gnu11 -O2 -Wall -Wextra -Werror \
  -I"${VPP_SRC}/src" \
  -I"${VPP_SRC}/src/vpp-api" \
  -I"${VPP_SRC}/src/vpp-api/vapi" \
  -I"${VPP_SRC}/src/vppinfra" \
  -I"${VPP_SRC}/build-root/install-vpp-native/vpp/include" \
  -I"${GEN_DIR}" \
  "${ROOT}/vpp-plugin/client/vrouter-vpp-api-bridge.c" \
  -L"${vapi_lib_dir}" -Wl,-rpath,"${vapi_lib_dir}" -lvppapiclient \
  -o "${VPP_SRC}/build-root/bin/vrouter-vpp-api-bridge"

test -x "${VPP_SRC}/build-root/bin/vrouter-vpp-api-bridge"
printf 'Pinned VPP VAPI client bridge compiled: %s\n' "${VPP_SRC}/build-root/bin/vrouter-vpp-api-bridge"
