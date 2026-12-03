# RX/TX Architecture

> Document ID: VROUTER-DP-003 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Overview

The dataplane uses DPDK poll-mode drivers through VPP. There are no interrupts on worker cores for
packet arrival. Each worker polls its assigned RX queues, processes a burst, and transmits on its
assigned TX queues.

## 2. RX path

```mermaid
flowchart LR
  W[Wire] --> MAC[NIC MAC]
  MAC --> DMA[DMA to mempool buffer]
  DMA --> DESC[RX descriptor ring]
  DESC --> POLL[Worker poll]
  POLL --> BURST[Burst of up to 64]
  BURST --> RSS[RSS hash + queue select]
  RSS --> GRAPH[VPP graph]
```

| Parameter | Default | Notes |
|---|---:|---|
| RX descriptors per queue | 4,096 | Tuned per NIC and rate |
| Poll burst | 64 | Larger bursts improve throughput, increase latency |
| Mempool cache | 512 per worker | Reduces ring contention |
| RSS queues | 8-64 per port | Derived from worker count |
| RSS hash | 5-tuple + VLAN | Stable across reboots |
| Promiscuous mode | Off | Explicit MAC/VLAN only |
| Multicast | Filtered | Joined groups only |

RX checksum offload is enabled where available; the driver marks bad checksums and the pipeline drops
them with a counter. VLAN stripping is enabled only when the original tag is preserved in metadata.

## 3. TX path

- The worker enqueues rewritten buffers to the port's TX queue.
- TX queue is selected by the egress interface and, for HQoS, by the scheduler's queue mapping.
- TX checksum and TSO offloads are used only when the packet has not been modified in a way that
  invalidates them.
- TX completion frees buffers to the owning mempool.
- TX ring full: the packet is dropped and counted; the worker does not spin indefinitely.

## 4. RSS and flow affinity

- RSS hash is computed by the NIC for IP 5-tuple, PPPoE session ID where supported, and VLAN.
- The hash-to-queue indirection table is configured at startup and not changed at runtime except during
  worker failure.
- Flow affinity is best-effort: a flow sticks to a worker unless the indirection table changes.
- Control-plane traffic is steered to a dedicated queue via flow director or a reserved queue.

## 5. Interrupts and link events

| Event | Handling |
|---|---|
| Link up/down | DPDK link event -> `vrouter-dp` -> interface state -> routing |
| RX queue empty | Poll continues; no interrupt |
| TX completion | Polled; no interrupt |
| NIC error (AER) | Logged, port reset if recoverable, alarm |
| MSI-X | Used only for link/error, bound to housekeeping cores |

## 6. Multi-port and LAG

- Each port has independent RX/TX queues and worker assignment.
- LACP (802.3ad) is supported in L2 mode; the hash is flow-based.
- A LAG member failure removes it from the hash; traffic rebalances.
- L3 ECMP is preferred over LAG for routed uplinks; LAG is for L2 wholesale.

## 7. Offload constraints

| Offload | Enabled | Constraint |
|---|---|---|
| RX checksum | Yes | Bad checksum counted and dropped |
| TX checksum | Yes | Recompute after NAT rewrite |
| TSO/GSO | Yes | Must respect per-subscriber shaping; segment count bounded |
| VLAN strip/insert | Yes | Preserve original tag in metadata |
| RSS | Yes | Hash stable; no rehash on policy change |
| Flow director | Control plane | Not for subscriber flows |
| SR-IOV | L2 wholesale | VF queues pinned to workers |

## 8. Performance tuning

- One worker per physical core; no SMT.
- RX and TX queues for a port on the same NUMA node as the NIC.
- Mempool per NUMA node; worker uses local pool.
- Batch size tuned per workload: 32 for latency, 64 for throughput.
- No cache-line sharing between workers for counters or queues.
- PCIe bandwidth checked against port count; a 2x100G port configuration requires Gen3 x16 or better.

## 9. Failure handling

| Failure | Behavior |
|---|---|
| RX descriptor exhaustion | Drop, count, alarm |
| Mempool exhaustion | Drop, count, alarm |
| TX ring full | Drop, count, backpressure signal to scheduler |
| Link flap | Interface down/up, routing reconvergence, alarm |
| Queue stall | Watchdog detects no progress, worker restart |
| NIC reset | Port reinitialized, queues reassigned, alarm |

## 10. Related documents

- `PACKET_PIPELINE.md`, `QUEUE_DESIGN.md`, `NUMA_DESIGN.md`
- `../01-architecture/HARDWARE_ABSTRACTION.md`
- `../10-decisions/ADR-0020.md`
