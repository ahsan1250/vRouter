#ifndef included_vrouter_hwcap_dpdk_h
#define included_vrouter_hwcap_dpdk_h

#include <stdint.h>

#define HWCAP_MAX_PORTS 256
#define HWCAP_BDF_LEN 32
#define HWCAP_NAME_LEN 64
#define HWCAP_DRIVER_LEN 32
#define HWCAP_VERSION_LEN 32

typedef struct {
    uint32_t port_id;
    char pci_bdf[HWCAP_BDF_LEN];
    char device_name[HWCAP_NAME_LEN];
    char driver_name[HWCAP_DRIVER_LEN];
  char dpdk_pmd[16];
    char dpdk_version[HWCAP_VERSION_LEN];
    uint32_t max_rx_queues;
    uint32_t max_tx_queues;
    uint32_t rx_queues;
    uint32_t tx_queues;
    uint32_t speed_capa;
    uint32_t link_speed_mbps;
    uint8_t link_up;
    uint8_t pci_bdf_known;
    uint8_t link_state_known;
    uint8_t current_speed_known;
    uint8_t queues_known;
    uint64_t rx_offload_capa;
    uint64_t tx_offload_capa;
    uint64_t rss_hash_types;
} hwcap_port_t;

/* Read-only query of ethdevs already owned by this process. */
int hwcap_dpdk_snapshot(hwcap_port_t *ports, uint32_t capacity, uint32_t *count);

#endif
