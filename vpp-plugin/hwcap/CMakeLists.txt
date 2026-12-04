# The VPP DPDK plugin and this observer must use the same VPP-bundled
# DPDK headers. Do not fall back to distro libdpdk-dev: Q-30 pins DPDK 26.07.
vpp_find_path(DPDK_INCLUDE_DIR PATH_SUFFIXES dpdk NAMES rte_ethdev.h)
if(NOT DPDK_INCLUDE_DIR)
  message(FATAL_ERROR "Pinned VPP DPDK headers (rte_ethdev.h) were not found")
endif()
include_directories(${DPDK_INCLUDE_DIR})

add_vpp_plugin(hwcap
  SOURCES
    hwcap_api.c
    hwcap_dpdk.c
  API_FILES
    hwcap.api
)
