#include <vlib/vlib.h>
#include <vlibapi/api.h>
#include <vlibapi/api_helper_macros.h>
#include <vnet/vnet.h>
#include <vnet/plugin/plugin.h>

#include <errno.h>
#include <string.h>
#include <sys/utsname.h>
#include <vpp/app/version.h>

#include "hwcap_dpdk.h"
#include "hwcap.api_enum.h"
#include "hwcap.api_types.h"
#include "hwcap.api.h"

static u16 hwcap_msg_id_base;

static void
hwcap_send_done(u32 client_index, u32 context, i32 retval, u32 count)
{
    vl_api_hwcap_dump_reply_t *reply =
        vl_msg_api_alloc_zero(sizeof(*reply));
    if (reply == NULL)
        return;
    reply->_vl_msg_id = htons(VL_API_HWCAP_DUMP_REPLY + hwcap_msg_id_base);
    reply->context = htonl(context);
    reply->retval = htonl(retval);
    reply->port_count = htonl(count);
    clib_memcpy(reply->vpp_version, VPP_BUILD_VER, sizeof(reply->vpp_version) - 1);
    struct utsname uts;
    if (uname(&uts) == 0)
        clib_memcpy(reply->kernel_release, uts.release, sizeof(reply->kernel_release) - 1);
    vl_api_send_msg(client_index, (u8 *)reply);
}

static void
vl_api_hwcap_dump_t_handler(vl_api_hwcap_dump_t *mp)
{
    hwcap_port_t ports[HWCAP_MAX_PORTS];
    u32 count = 0;
    int rv = hwcap_dpdk_snapshot(ports, HWCAP_MAX_PORTS, &count);

    if (rv != 0) {
        hwcap_send_done(mp->client_index, mp->context, rv, 0);
        return;
    }

    for (u32 i = 0; i < count; ++i) {
        vl_api_hwcap_details_t *reply =
            vl_msg_api_alloc_zero(sizeof(*reply));
        if (reply == NULL) {
            hwcap_send_done(mp->client_index, mp->context, -ENOMEM, i);
            return;
        }
        reply->_vl_msg_id = htons(VL_API_HWCAP_DETAILS + hwcap_msg_id_base);
        reply->context = mp->context;
        reply->port_id = htonl(ports[i].port_id);
        clib_memcpy(reply->pci_bdf, ports[i].pci_bdf, sizeof(reply->pci_bdf));
        clib_memcpy(reply->device_name, ports[i].device_name, sizeof(reply->device_name));
        clib_memcpy(reply->driver_name, ports[i].driver_name, sizeof(reply->driver_name));
        clib_memcpy(reply->dpdk_pmd, ports[i].dpdk_pmd, sizeof(reply->dpdk_pmd));
        clib_memcpy(reply->dpdk_version, ports[i].dpdk_version, sizeof(reply->dpdk_version));
        reply->pci_bdf_known = ports[i].pci_bdf_known;
        reply->link_state_known = ports[i].link_state_known;
        reply->current_speed_known = ports[i].current_speed_known;
        reply->queues_known = ports[i].queues_known;
        reply->rx_queues = htonl(ports[i].rx_queues);
        reply->tx_queues = htonl(ports[i].tx_queues);
        reply->max_rx_queues = htonl(ports[i].max_rx_queues);
        reply->max_tx_queues = htonl(ports[i].max_tx_queues);
        reply->speed_capa = htonl(ports[i].speed_capa);
        reply->link_speed_mbps = htonl(ports[i].link_speed_mbps);
        reply->link_up = ports[i].link_up;
        reply->rx_offload_capa = clib_host_to_net_u64(ports[i].rx_offload_capa);
        reply->tx_offload_capa = clib_host_to_net_u64(ports[i].tx_offload_capa);
        reply->rss_hash_types = clib_host_to_net_u64(ports[i].rss_hash_types);
        vl_api_send_msg(mp->client_index, (u8 *)reply);
    }

    hwcap_send_done(mp->client_index, mp->context, 0, count);
}

static void
vl_api_hwcap_details_t_handler(vl_api_hwcap_details_t *mp)
{
    (void)mp;
}

static void
vl_api_hwcap_dump_reply_t_handler(vl_api_hwcap_dump_reply_t *mp)
{
    (void)mp;
}

static clib_error_t *
hwcap_api_hookup(vlib_main_t *vm)
{
    (void)vm;
    hwcap_msg_id_base = setup_message_id_table();
#define _(N, n)                                                                 \
    vl_msg_api_set_handlers(VL_API_##N + hwcap_msg_id_base, #n,                 \
                            vl_api_##n##_t_handler, vl_noop_handler,            \
                            vl_api_##n##_t_endian, vl_api_##n##_t_print,        \
                            sizeof(vl_api_##n##_t), 1);
    foreach_vl_msg_name_crc_hwcap;
#undef _
    return 0;
}
VLIB_API_INIT_FUNCTION(hwcap_api_hookup);

VLIB_PLUGIN_REGISTER() = {
    .version = "0.1.0",
    .description = "Read-only DPDK hardware capability inventory"
};
