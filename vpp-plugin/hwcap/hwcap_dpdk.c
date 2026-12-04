#include "hwcap_dpdk.h"

#include <errno.h>
#include <stdio.h>
#include <string.h>

#include <rte_ethdev.h>
#include <rte_version.h>

static void
copy_text(char *dst, size_t dst_len, const char *src)
{
    if (dst_len == 0)
        return;
    if (src == NULL)
        src = "";
    (void)snprintf(dst, dst_len, "%s", src);
}

static void
copy_pci_bdf(char *dst, size_t dst_len, const char *device_name)
{
    unsigned domain = 0, bus = 0, device = 0, function = 0;
    int consumed = 0;

    if (dst_len == 0)
        return;
    dst[0] = '\0';
    if (device_name == NULL)
        return;

    /* Accept only a complete PCI BDF; never trim representor suffixes into a false match. */
    if (sscanf(device_name, "%4x:%2x:%2x.%1x%n",
               &domain, &bus, &device, &function, &consumed) == 4 &&
        device_name[consumed] == '\0' && domain <= 0xffff &&
        bus <= 0xff && device <= 0x1f && function <= 7) {
        (void)snprintf(dst, dst_len, "%04x:%02x:%02x.%x",
                       domain, bus, device, function);
    }
}

int
hwcap_dpdk_snapshot(hwcap_port_t *ports, uint32_t capacity, uint32_t *count)
{
    uint16_t port_id;
    uint32_t used = 0;

    if (ports == NULL || count == NULL || capacity == 0)
        return -EINVAL;

    memset(ports, 0, sizeof(*ports) * capacity);
    RTE_ETH_FOREACH_DEV(port_id) {
        struct rte_eth_dev_info info;
        struct rte_eth_link link;
        hwcap_port_t *out;

        if (used >= capacity)
            return -ENOSPC;

        memset(&info, 0, sizeof(info));
        memset(&link, 0, sizeof(link));
        if (rte_eth_dev_info_get(port_id, &info) != 0)
            continue;

        int link_rc = rte_eth_link_get_nowait(port_id, &link);
        out = &ports[used++];
        out->port_id = port_id;
        char device_name[64] = {0};
        if (rte_eth_dev_get_name_by_port(port_id, device_name) != 0)
            device_name[0] = 0;
        copy_text(out->device_name, sizeof(out->device_name), device_name);
        copy_pci_bdf(out->pci_bdf, sizeof(out->pci_bdf), out->device_name);
        out->pci_bdf_known = out->pci_bdf[0] != '\0';
        copy_text(out->driver_name, sizeof(out->driver_name), info.driver_name);
        const char *pmd = info.driver_name;
        if (pmd != NULL && strncmp(pmd, "net_", 4) == 0)
            pmd += 4;
        copy_text(out->dpdk_pmd, sizeof(out->dpdk_pmd), pmd);
        const char *dpdk_version = rte_version();
        if (dpdk_version != NULL && strncmp(dpdk_version, "DPDK ", 5) == 0)
            dpdk_version += 5;
        copy_text(out->dpdk_version, sizeof(out->dpdk_version), dpdk_version);
        out->max_rx_queues = info.max_rx_queues;
        out->max_tx_queues = info.max_tx_queues;
        out->speed_capa = info.speed_capa;
        out->link_state_known = link_rc == 0;
        out->current_speed_known = link_rc == 0 && link.link_speed > 0;
        out->link_speed_mbps = out->current_speed_known ? link.link_speed : 0;
        out->link_up = link_rc == 0 && link.link_status == RTE_ETH_LINK_UP;
        /* Current queue counts are VPP configuration facts, not ethdev maxima. */
        out->queues_known = 0;
        out->rx_offload_capa = info.rx_offload_capa;
        out->tx_offload_capa = info.tx_offload_capa;
        out->rss_hash_types = info.flow_type_rss_offloads;
    }

    *count = used;
    return 0;
}
