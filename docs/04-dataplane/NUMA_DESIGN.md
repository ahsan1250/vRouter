# NUMA Design

> Document ID: VROUTER-DP-005 | Version: 0.1.0-draft | Status: Draft for review
> Phase: 1 | Last updated: 2026-12-03

## 1. Target topology

Baseline: Dell PowerEdge R640, 2 sockets, 24-28 physical cores per socket, 6 memory channels per socket,
2 NUMA nodes. NICs are installed on a PCIe riser attached to one socket; ports on the same card share a
NUMA node.

```mermaid
flowchart TB
  subgraph N0["NUMA node 0"]
    C0[cores 0-13]
    M0[memory channels]
    PCI0[PCIe root 0]
    NIC0[100G port 0]
  end
  subgraph N1["NUMA node 1"]
    C1[cores 14-27]
    M1[memory channels]
    PCI1[PCIe root 1]
    NIC1[100G port 1]
  end
  C0 --- M0
  C1 --- M1
  PCI0 --- NIC0
  PCI1 --- NIC1
  C0 <-.UPI.-> C1
```

## 2. Core allocation (example: 2 x 24 cores, 48 total)

| Range | Count | Use | Isolation |
|---|---:|---|---|
| 0-1 | 2 | OS, systemd, interrupts | housekeeping |
| 2-5 | 4 | control plane (routing, subscriber) | cgroup cpuset |
| 6-7 | 2 | policy, config, API | cgroup cpuset |
| 8-9 | 2 | telemetry, log | cgroup cpuset |
| 10-13 | 4 | database and management | cgroup cpuset |
| 14-31 | 18 | dataplane workers node 0 | isolcpus, nohz_full |
| 32-47 | 16 | dataplane workers node 1 | isolcpus, nohz_full |

The exact split is computed by `vrouter-hwprobe` from core count, port count, and queue count. The
control plane never shares a physical core with a worker.

## 3. Memory policy

- Worker mempools: `MPOL_BIND` to the local NUMA node.
- FIB tables: allocated on the node of the worker that reads them; replicated per node if needed.
- Session tables: per-worker, local node.
- Control-plane heaps: `MPOL_PREFERRED` to the node running the service; no cross-node thrash.
- Hugepages: reserved per node proportional to worker count.
- No `MPOL_INTERLEAVE` for hot data; it increases latency variance.

## 4. Queue affinity

- RX queue of a port is assigned to a worker on the same NUMA node as the port.
- TX queue is chosen on the same node where possible; cross-node TX is counted and alarmed.
- If a port's node has insufficient cores, queue count is reduced rather than crossing nodes.
- RSS indirection table is configured so that each queue maps to a local worker.

## 5. Cross-NUMA detection

| Check | Method | Action |
|---|---|---|
| Mempool node mismatch | Compare worker node to mempool node | Refuse start |
| Queue node mismatch | Compare queue node to worker node | Warn, reconfigure |
| TX cross-node | Per-packet node check in debug builds | Count in production, alarm |
| Memory access latency | `perf` uncore counters in benchmark | Tune allocation |

## 6. Kernel boot parameters

```text
default_hugepagesz=1G hugepagesz=1G hugepages=16
isolcpus=14-47 nohz_full=14-47 rcu_nocbs=14-47
intel_iommu=on iommu=pt
processor.max_cstate=1 intel_idle.max_cstate=1
transparent_hugepage=never
```

Parameters are validated by `vrouter-hwprobe`; a mismatch is a warning or a boot refusal depending on
severity.

## 7. Failure and degradation

| Condition | Behavior |
|---|---|
| Single NUMA node only | Supported; all workers on node 0; capacity reduced |
| Port on remote node | Supported with warning; performance target may not be met |
| Insufficient local cores | Reduce queues/workers; alarm; throughput target invalid |
| Memory allocation on wrong node | Refuse start in strict mode; warn in permissive mode |
| UPI saturation | Detect via benchmark; report as scalability limit |

## 8. Test requirements

- Topology detection matches `lscpu`/`numactl` output.
- Every worker's mempool and queues are local.
- Cross-node packet count is zero in the standard benchmark.
- Scaling test: throughput vs. worker count per node.
- Failure test: remove one node's workers, verify traffic redistribution.

## 9. Related documents

- `../01-architecture/HARDWARE_ABSTRACTION.md`
- `RX_TX_ARCHITECTURE.md`, `MEMORY_OWNERSHIP.md`
- `../05-performance/CPU_BUDGET.md`
- `../10-decisions/ADR-0013.md`
