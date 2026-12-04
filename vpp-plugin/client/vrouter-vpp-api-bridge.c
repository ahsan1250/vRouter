#define _GNU_SOURCE
#include <vapi/vapi.h>
#include "hwcap.api.vapi.h"

#include <errno.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX_PORTS 256

typedef struct {
    vapi_payload_hwcap_details ports[MAX_PORTS];
    size_t count;
    uint32_t expected_count;
    int32_t retval;
    bool done;
    char vpp_version[64];
    char kernel_release[128];
} result_t;

static void
json_string(const char *value)
{
    const unsigned char *p = (const unsigned char *)(value ? value : "");
    putchar('"');
    for (; *p; ++p) {
        switch (*p) {
        case '"': fputs("\\\"", stdout); break;
        case '\\': fputs("\\\\", stdout); break;
        case '\n': fputs("\\n", stdout); break;
        case '\r': fputs("\\r", stdout); break;
        case '\t': fputs("\\t", stdout); break;
        default:
            if (*p < 0x20)
                printf("\\u%04x", *p);
            else
                putchar(*p);
        }
    }
    putchar('"');
}

static vapi_error_e
on_details(vapi_ctx_t ctx, void *opaque, vapi_error_e rv, bool is_last,
           vapi_payload_hwcap_details *details)
{
    (void)ctx;
    (void)is_last;
    result_t *result = opaque;
    if (rv != VAPI_OK)
        return rv;
    if (details == NULL)
        return VAPI_OK;
    if (result->count >= MAX_PORTS)
        return VAPI_EINVAL;
    result->ports[result->count++] = *details;
    return VAPI_OK;
}

static vapi_error_e
on_reply(vapi_ctx_t ctx, void *opaque, vapi_error_e rv, bool is_last,
         vapi_payload_hwcap_dump_reply *reply)
{
    (void)ctx;
    (void)is_last;
    result_t *result = opaque;
    if (rv != VAPI_OK)
        return rv;
    if (reply == NULL)
        return VAPI_EINVAL;
    result->retval = reply->retval;
    result->expected_count = reply->port_count;
    snprintf(result->vpp_version, sizeof(result->vpp_version), "%s", reply->vpp_version);
    snprintf(result->kernel_release, sizeof(result->kernel_release), "%s", reply->kernel_release);
    result->done = true;
    return VAPI_OK;
}

static void
emit_result(const result_t *result)
{
    printf("{\"schema_version\":\"vrouter.hwcap.runtime/v1\",");
    printf("\"kernel_release\":");
    json_string(result->kernel_release);
    printf(",\"vpp_version\":");
    json_string(result->vpp_version);
    printf(",\"ports\":[");
    for (size_t i = 0; i < result->count; ++i) {
        const vapi_payload_hwcap_details *p = &result->ports[i];
        if (i) putchar(',');
        printf("{\"port_id\":%" PRIu32 ",", p->port_id);
        printf("\"pci_bdf\":"); json_string(p->pci_bdf);
        printf(",\"pci_bdf_known\":%s", p->pci_bdf_known ? "true" : "false");
        printf(",\"device_name\":"); json_string(p->device_name);
        printf(",\"driver_name\":"); json_string(p->driver_name);
        printf(",\"dpdk_pmd\":"); json_string(p->dpdk_pmd);
        printf(",\"dpdk_version\":"); json_string(p->dpdk_version);
        printf(",\"link_state_known\":%s", p->link_state_known ? "true" : "false");
        printf(",\"current_speed_known\":%s", p->current_speed_known ? "true" : "false");
        printf(",\"queues_known\":%s", p->queues_known ? "true" : "false");
        printf(",\"rx_queues\":%" PRIu32, p->rx_queues);
        printf(",\"tx_queues\":%" PRIu32, p->tx_queues);
        printf(",\"max_rx_queues\":%" PRIu32, p->max_rx_queues);
        printf(",\"max_tx_queues\":%" PRIu32, p->max_tx_queues);
        printf(",\"speed_capa\":%" PRIu32, p->speed_capa);
        printf(",\"link_speed_mbps\":%" PRIu32, p->link_speed_mbps);
        printf(",\"link_up\":%s", p->link_up ? "true" : "false");
        printf(",\"rx_offload_capa\":%" PRIu64, p->rx_offload_capa);
        printf(",\"tx_offload_capa\":%" PRIu64, p->tx_offload_capa);
        printf(",\"rss_hash_types\":%" PRIu64 "}", p->rss_hash_types);
    }
    printf("]}\n");
}

int
main(int argc, char **argv)
{
    const char *socket_path = "/run/vpp/api.sock";
    if (argc == 3 && strcmp(argv[1], "--socket") == 0)
        socket_path = argv[2];
    else if (argc != 1) {
        fprintf(stderr, "usage: %s [--socket PATH]\n", argv[0]);
        return 2;
    }

    vapi_ctx_t ctx = NULL;
    vapi_error_e rv = vapi_ctx_alloc(&ctx);
    if (rv != VAPI_OK || ctx == NULL) {
        fprintf(stderr, "vapi_ctx_alloc failed: %d\n", rv);
        return 10;
    }
    rv = vapi_connect_ex(ctx, "vrouter-hwprobe", socket_path, 8, 256,
                         VAPI_MODE_BLOCKING, true, true);
    if (rv != VAPI_OK) {
        fprintf(stderr, "VPP API connect failed (%d) socket=%s\n", rv, socket_path);
        vapi_ctx_free(ctx);
        return 11;
    }

    result_t result = {0};
    vapi_msg_hwcap_dump *request = vapi_alloc_hwcap_dump(ctx);
    if (request == NULL) {
        fprintf(stderr, "VPP API request allocation failed\n");
        vapi_disconnect(ctx);
        vapi_ctx_free(ctx);
        return 12;
    }
    rv = vapi_hwcap_dump(ctx, request, on_reply, &result, on_details, &result);
    if (rv != VAPI_OK || !result.done) {
        fprintf(stderr, "VPP hwcap dump failed: api=%d retval=%d done=%d\n",
                rv, result.retval, result.done);
        vapi_disconnect(ctx);
        vapi_ctx_free(ctx);
        return 13;
    }
    if (result.retval != 0 || result.count != result.expected_count) {
        fprintf(stderr, "VPP hwcap dump incomplete: retval=%d expected=%" PRIu32 " received=%zu\n",
                result.retval, result.expected_count, result.count);
        vapi_disconnect(ctx);
        vapi_ctx_free(ctx);
        return 14;
    }

    emit_result(&result);
    vapi_disconnect(ctx);
    vapi_ctx_free(ctx);
    return 0;
}
