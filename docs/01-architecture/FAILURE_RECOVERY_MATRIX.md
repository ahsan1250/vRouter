# Failure Recovery Matrix

> Document ID: VROUTER-AR-008 | Version: 0.1.0-audit | Status: Draft for owner review
> Phase: 4 | Last updated: 2026-12-03

**All recovery times and RPO values below are provisional targets or design expectations.** No failure
test has been executed. A value marked `TBD` is not an approved objective. This matrix does not make
v1 highly available; ADR-0021 remains a single-node decision.

## 1. Definitions

| Term | Meaning in this document |
|---|---|
| Existing sessions preserved | The control-plane session record and the dataplane forwarding entry survive, or the dataplane entry is rebuilt from current control-plane state without subscriber re-authentication |
| Existing forwarding continues | Packets for established sessions continue to be forwarded during the failure and recovery |
| NAT/PBA preserved | Existing outside address/port mappings and block assignments remain valid and are not reallocated to another subscriber |
| Re-authentication required | The subscriber must repeat PPPoE/IPoE authentication or DHCP binding before traffic resumes |
| RPO | Maximum data loss window, measured from the last durable checkpoint or committed transaction |
| RTO | Time from failure to the stated recovery point; the recovery point is named in each row |

The 30-second checkpoint interval comes from `ADR-0007` and `CONTROL_PLANE_ARCHITECTURE.md`. It is a
design value, not a measured recovery objective.

## 2. Summary matrix

| ID | Failure | Forwarding | Existing sessions | NAT/PBA | Re-auth | RADIUS/accounting | Recovery mechanism | RPO | RTO | Benchmark |
|---|---|---|---|---|---|---|---|---|---|---|
| FR-01 | Subscriber service crash | Continues | Dataplane preserved; control-plane records up to 30 s stale | Preserved | No for existing dataplane sessions; possible for stale control-plane records | Interim updates delayed; reconcile after restart | systemd restart, load checkpoint, reconcile dataplane, pause new auth | <= 30 s control-plane session metadata | <= 5 s process; <= 30 s reconcile (provisional) | F-03, B-21 |
| FR-02 | Routing service crash | Continues on existing FIB | Preserved | Preserved | No | Unaffected | systemd restart, replay config, re-establish protocols, reconcile FIB | Routing checkpoint/replay; no committed config loss | <= 5 s process; <= 3 s convergence for 10K prefixes (provisional) | F-02, B-18 |
| FR-03 | Policy service crash | Continues on existing VPP policy | Preserved | Existing mappings preserved; new allocations may fail | No | Unaffected | systemd restart, reload policy, reconcile VPP | Policy config in PostgreSQL; dynamic state up to 30 s stale | <= 5 s process (provisional) | F-04 |
| FR-04 | VPP/dataplane crash | Stops during restart | Dataplane lost; control-plane state preserved if subscriber service is alive | Existing mappings lost; rebuilt from checkpoint/policy; recent mappings may be lost | Not required if checkpoint is current; required for sessions newer than checkpoint | Accounting gap; reconcile interim/stop records | systemd restart, restore ports, reinstall sessions, reconcile NAT/PBA | <= 30 s for session/NAT state | <= 60 s full restore (provisional) | F-09, B-22 |
| FR-05 | PostgreSQL crash | Continues | Preserved | Preserved | No for existing; new auth/lease may fail closed | Writes fail; accounting and lease writes spool | systemd restart; reads from cache; replay/spool drain | Committed config 0; leases since last commit may be lost | Service restart TBD; restore from backup TBD | F-18 |
| FR-06 | Disk failure | Continues on RAID-1 survivor; stops if both disks fail | Preserved for single disk; lost for both | Preserved for single disk; lost for both | No for single disk; yes for both | Spool to survivor; reconcile after repair | RAID rebuild; replace disk; if both fail, power-loss recovery | Up to 30 s checkpoint; DB WAL/backup dependent | Rebuild hours; both-disk case follows FR-07 | Proposed F-31 |
| FR-07 | Complete server power loss | Stops | All dataplane sessions lost; control-plane state from checkpoint/DB | Lost; restored from checkpoint; recent mappings may be lost | Required for sessions not in checkpoint or stale state | Reconciliation required for the outage window | Boot, filesystem recovery, load checkpoint, reconcile, re-auth fallback | <= 30 s session/NAT; committed config 0 | <= 120 s to first packet (provisional); full 100K restore TBD | F-30 |
| FR-08 | NIC failure | Single port stops; other port continues; no redundancy means partial or total outage | Preserved | Preserved | No | Unaffected; accounting continues | Link event, BFD/route reconvergence, LAG failover if configured | 0 for established sessions | BFD <= 150 ms; reconvergence <= 1 s (provisional) | F-10, F-11 |
| FR-09 | Kernel panic | Stops | All dataplane sessions lost; control-plane state from checkpoint/DB | Lost; restored from checkpoint | Required for sessions not in checkpoint or stale state | Reconciliation required for the outage window | Reboot, crash dump if enabled, checkpoint restore, reconcile | <= 30 s session/NAT; committed config 0 | Boot + recovery; <= 120 s to first packet TBD | Proposed F-32 |

## 3. Detailed failure analysis

### 3.1 FR-01 Subscriber service crash

| Question | Answer |
|---|---|
| Existing sessions preserved? | Dataplane sessions continue. The subscriber service loses in-memory deltas since the last 30-second checkpoint. Sessions created after the checkpoint may exist only in VPP and not in the restarted control plane. |
| Forwarding continues? | Yes, for established dataplane sessions. New authentication is paused or fails with a defined error. |
| NAT/PBA preserved? | Yes. The policy service and VPP own the dataplane mappings; the subscriber crash does not remove them. |
| Re-authentication required? | Not for established dataplane sessions. Sessions missing from the checkpoint may require reconciliation or re-authentication before the control plane can manage them. |
| RADIUS accounting reconciliation? | Interim updates may be delayed. After restart, the subscriber service must reconcile session IDs and accounting sequence numbers; missing intervals are a gap, not a silent success. |
| Recovery mechanism | systemd restart; load checkpoint; reconcile against VPP session tables; resume new authentication; emit an alarm for the stale window. |
| RPO/RTO | RPO <= 30 s for control-plane session metadata. RTO <= 5 s process restart and <= 30 s reconcile are provisional. |
| Must be benchmarked | Kill subscriber at 100K sessions; measure traffic loss, session count before/after, number of stale records, re-auth count, accounting gaps, and reconcile time. |

### 3.2 FR-02 Routing service crash

| Question | Answer |
|---|---|
| Existing sessions preserved? | Yes. Subscriber and NAT state are independent of the routing process. |
| Forwarding continues? | Yes, using the FIB already installed in VPP. The FIB is not flushed on routing-process death. |
| NAT/PBA preserved? | Yes. |
| Re-authentication required? | No. |
| RADIUS accounting reconciliation? | Not required for the routing crash itself. |
| Recovery mechanism | systemd restart; reload running config; re-establish BGP/OSPF/IS-IS adjacencies; replay or recompute the RIB; reconcile FIB with generation tags. |
| RPO/RTO | Routing checkpoint and protocol replay; no committed config loss. RTO <= 5 s process and <= 3 s convergence for 10K prefixes are provisional. Full 2M-route convergence is not bounded by the current documents. |
| Must be benchmarked | Kill routing with 2M IPv4 and 1M IPv6 routes; measure FIB preservation, route withdrawal, convergence, churn, and any forwarding drop. |

### 3.3 FR-03 Policy service crash

| Question | Answer |
|---|---|
| Existing sessions preserved? | Yes. |
| Forwarding continues? | Yes, using existing VPP ACL/NAT/QoS state. New policy commits and some new NAT/PBA allocations may fail. |
| NAT/PBA preserved? | Existing mappings and blocks remain. New block allocation may be control-plane assisted; if the policy service is down, new subscribers may be rejected or use a cached policy. |
| Re-authentication required? | No for existing sessions. New sessions may fail until policy is restored. |
| RADIUS accounting reconciliation? | Not required for the policy crash itself; CoA transactions in flight may need retry or NAK. |
| Recovery mechanism | systemd restart; reload policy from PostgreSQL; reconcile VPP objects by generation; verify no duplicate block assignment. |
| RPO/RTO | Policy configuration is in PostgreSQL. Dynamic state is checkpointed; up to 30 s may be stale. RTO <= 5 s is provisional. |
| Must be benchmarked | Kill policy with active NAT/PBA and CoA; measure existing flow preservation, new allocation failures, CoA NAKs, duplicate block detection, and reconcile time. |

### 3.4 FR-04 VPP/dataplane crash

| Question | Answer |
|---|---|
| Existing sessions preserved? | Dataplane sessions are lost. Control-plane session records survive if the subscriber service is alive. Sessions are reinstalled from control-plane state, not renegotiated at PPP. |
| Forwarding continues? | No. Traffic stops during VPP restart and reconciliation. |
| NAT/PBA preserved? | Existing mappings are lost with VPP. They are rebuilt from the policy checkpoint and allocation journal. Mappings created after the last checkpoint may be lost; reusing an outside port without reconciliation could create a duplicate assignment. New allocations must fail closed until reconciliation completes. |
| Re-authentication required? | Not required for sessions present in the control-plane checkpoint. Sessions created after the checkpoint may require re-authentication. |
| RADIUS accounting reconciliation? | Required for the outage window. Accounting stop/interim records may be missing; reconcile with RADIUS and mark gaps. |
| Recovery mechanism | systemd restart; restore ports and hugepages; reinstall sessions; reconcile NAT/PBA and QoS; verify generation; mark ready only after session count and mapping checks pass. |
| RPO/RTO | RPO <= 30 s for session/NAT state. RTO <= 60 s full restore is provisional. The 60 s target covers 100K sessions only if reinstall and reconciliation are parallelised. |
| Must be benchmarked | Kill VPP with 100K sessions and 4M NAT sessions; measure outage, restore time, session count, NAT/PBA loss, duplicate block detection, accounting gaps, and re-auth count. |

### 3.5 FR-05 PostgreSQL crash

| Question | Answer |
|---|---|
| Existing sessions preserved? | Yes, in memory and VPP. |
| Forwarding continues? | Yes. Configuration writes, new lease persistence, and audit writes degrade. |
| NAT/PBA preserved? | Yes. |
| Re-authentication required? | Not for existing sessions. New PPPoE sessions that require a durable lease write before activation may fail closed. IPoE may use the in-memory allocator and spool writes, depending on policy. |
| RADIUS accounting reconciliation? | Accounting records spool; after recovery, replay and reconcile sequence gaps. |
| Recovery mechanism | systemd restart; PostgreSQL WAL recovery; services reconnect; spool drain; verify config generation and lease uniqueness. |
| RPO/RTO | Committed configuration should have zero loss if PostgreSQL WAL is durable. Leases and accounting since the last commit may be lost. Service restart and restore RTO are TBD; no measured restore drill exists. |
| Must be benchmarked | Stop PostgreSQL under config commits, lease allocation, and accounting load; measure forwarding, new session success, spool growth, replay time, duplicate lease prevention, and data loss. |

### 3.6 FR-06 Disk failure

| Question | Answer |
|---|---|
| Existing sessions preserved? | A single NVMe failure under RAID-1 should not stop the OS or VPP; sessions remain in memory. Both disks failing is a power-loss-class outage. |
| Forwarding continues? | Yes on the RAID-1 survivor. Log spool and checkpoints may slow or fail during rebuild. |
| NAT/PBA preserved? | Yes in memory. Checkpoint and allocation-journal writes may fail; new allocations must fail closed if durability is required. |
| Re-authentication required? | No for a single disk failure. Yes for a double-disk failure after reboot. |
| RADIUS accounting reconciliation? | Spool to the survivor; reconcile after repair. If the spool is lost, mark the gap. |
| Recovery mechanism | Replace the failed NVMe; RAID rebuild; verify filesystem, PostgreSQL, ClickHouse, and checkpoint integrity. |
| RPO/RTO | Up to 30 s checkpoint; database RPO depends on WAL and backup. Rebuild takes hours and is an operational RTO, not a packet-forwarding RTO. |
| Must be benchmarked | Pull one NVMe under load; measure forwarding, RAID rebuild, checkpoint failures, DB behaviour, log loss, and recovery. Repeat with both disks to validate the power-loss path. |

### 3.7 FR-07 Complete server power loss

| Question | Answer |
|---|---|
| Existing sessions preserved? | No dataplane session survives. Control-plane state is recovered from the last checkpoint and PostgreSQL. |
| Forwarding continues? | No. The server is down until boot and reconciliation complete. |
| NAT/PBA preserved? | Restored from checkpoint and allocation journal. Mappings created after the last checkpoint are lost. Block reuse must be reconciled before new allocations to avoid duplicate outside ports. |
| Re-authentication required? | Yes for sessions not present in the checkpoint or whose state is stale. This is consistent with ADR-0021's node-loss posture. |
| RADIUS accounting reconciliation? | Required. Accounting stop/interim records for the outage window are missing; reconcile with RADIUS and mark gaps. |
| Recovery mechanism | Boot, filesystem journal recovery, load checkpoint, restore PostgreSQL, reinstall sessions, reconcile NAT/PBA, fall back to RADIUS re-authentication where state is incomplete. |
| RPO/RTO | RPO <= 30 s for session/NAT state; committed config 0. RTO <= 120 s to first packet is provisional. Full 100K session restoration and re-authentication time is TBD. |
| Must be benchmarked | Pull power at 100K sessions and 4M NAT sessions; measure boot, checkpoint recovery, session count, re-auth count, NAT/PBA duplicates, accounting gaps, and time to first packet and full service. |

### 3.8 FR-08 NIC failure

| Question | Answer |
|---|---|
| Existing sessions preserved? | Yes. A port failure does not delete subscriber state. |
| Forwarding continues? | On the surviving port or LAG member. If the only access/uplink port fails, traffic for that path stops until repair or reconvergence. |
| NAT/PBA preserved? | Yes. |
| Re-authentication required? | No. |
| RADIUS accounting reconciliation? | Not required for the link event itself. Session termination due to prolonged outage may require accounting stop. |
| Recovery mechanism | Link event to VPP; BFD/route withdrawal; LAG member removal; reconvergence; alarm. |
| RPO/RTO | No data loss for established sessions. BFD <= 150 ms and reconvergence <= 1 s are provisional. |
| Must be benchmarked | Disable one port, then the whole card; measure BFD, reconvergence, session preservation, LAG failover, NAT preservation, and accounting continuity. |

### 3.9 FR-09 Kernel panic

| Question | Answer |
|---|---|
| Existing sessions preserved? | No dataplane session survives. Control-plane state is recovered from checkpoint and PostgreSQL. |
| Forwarding continues? | No. |
| NAT/PBA preserved? | Restored from checkpoint; recent mappings may be lost. |
| Re-authentication required? | Yes for sessions not in the checkpoint or stale. |
| RADIUS accounting reconciliation? | Required for the outage window. |
| Recovery mechanism | Reboot; crash dump if kdump is enabled; filesystem recovery; checkpoint restore; reconcile; re-auth fallback. |
| RPO/RTO | Same as power loss: <= 30 s session/NAT, committed config 0. RTO <= 120 s to first packet is provisional; full restore TBD. |
| Must be benchmarked | Trigger a controlled panic at 100K sessions; measure crash dump capture, boot, filesystem recovery, checkpoint restore, session loss, NAT duplicates, and accounting gaps. |

## 4. Reconciliation with ADR-0021 and PROCESS_ARCHITECTURE

| Claim | Source | Reconciliation |
|---|---|---|
| v1 is single-node; no inter-node state sync | ADR-0021 | Consistent. Every failure in this matrix is recovered on the same node or requires external re-authentication. |
| Subscriber re-authentication after node loss is expected; RADIUS/accounting are the backstop | ADR-0021 | Consistent with FR-07 and FR-09. It also applies to FR-04 when the control-plane checkpoint is stale. |
| Checkpoints every 30 s and on graceful shutdown | ADR-0007 | Defines the RPO for FR-01, FR-04, FR-07 and FR-09. It is not a measured RPO. |
| On restart, sessions are restored from checkpoint and reconciled before ready | ADR-0007, PROCESS_ARCHITECTURE | Consistent for process restarts. It does not guarantee zero loss after power loss or a stale checkpoint. |
| Control-plane process crash <= 5 s, no session loss | PERFORMANCE_REQUIREMENTS | Only true if the dataplane is alive and the checkpoint covers the session. It is not true for a subscriber crash with stale in-memory state. |
| Dataplane process crash <= 60 s full restore | PERFORMANCE_REQUIREMENTS | Provisional. It assumes the control plane is alive and NAT/PBA reconciliation is fast. |
| Losing all VPP state is recoverable without re-authenticating subscribers | SYSTEM_ARCHITECTURE section 6 | Too strong for node loss. It is true only for a VPP process restart with current control-plane state. Power loss and kernel panic require re-auth for stale sessions. |
| Dataplane restart: PPP state not renegotiated | PPPOE.md | True for a VPP-only restart with control-plane PPP state intact. Power loss or kernel panic loses the PPP FSM and requires CPE reconnection or re-authentication. |
| A/B upgrade keeps dataplane if ABI compatible | PROCESS_ARCHITECTURE | Consistent for control-plane-only upgrades. A dataplane ABI change is a separate outage and follows FR-04. |

The following wording changes are recommended but not applied in this audit:

1. `SYSTEM_ARCHITECTURE.md` section 6: replace "without re-authenticating subscribers" with
   "without re-authentication when the control-plane checkpoint is current; node loss may require
   re-authentication."
2. `PERFORMANCE_REQUIREMENTS.md` section 12: add RPO and the checkpoint dependency to each recovery
   target.
3. `PROCESS_ARCHITECTURE.md` section 4.1: state that "sessions may re-authenticate if state stale"
   applies to any dataplane or node restart, not only upgrades.
4. `PPPOE.md` section 11: distinguish VPP-only restart from node loss; the latter loses PPP FSM state.

## 5. What must be benchmarked

| Benchmark | Failure | Key evidence |
|---|---|---|
| Kill subscriber service | FR-01 | Session count, stale records, re-auth count, accounting gaps |
| Kill routing service | FR-02 | FIB preservation, convergence, route churn |
| Kill policy service | FR-03 | Existing flow preservation, new allocation failures, duplicate blocks |
| Kill VPP | FR-04 | Outage, restore time, NAT/PBA loss, duplicate blocks, re-auth |
| Stop PostgreSQL | FR-05 | New session success, spool growth, replay, data loss |
| Pull one NVMe | FR-06 | Forwarding, RAID rebuild, checkpoint/DB behaviour |
| Pull power | FR-07 | Boot, checkpoint restore, re-auth, accounting gaps |
| Disable port/card | FR-08 | BFD, reconvergence, LAG failover, session preservation |
| Trigger panic | FR-09 | Crash dump, boot, restore, re-auth, accounting gaps |

No benchmark result exists. The matrix is a test specification, not evidence.

## 6. Related documents

- `../10-decisions/ADR-0021.md`, `ADR-0007.md`
- `PROCESS_ARCHITECTURE.md`, `SYSTEM_ARCHITECTURE.md`, `CONTROL_PLANE_ARCHITECTURE.md`
- `../02-subsystems/PPPOE.md`, `IPOE.md`, `NAT44.md`, `PBA.md`, `CGNAT.md`
- `../05-performance/PERFORMANCE_REQUIREMENTS.md`, `MEMORY_BUDGET.md`
- `../09-testing/FAILURE_TEST_STRATEGY.md`
- `CROSS_DOCUMENT_FEASIBILITY_AUDIT.md`, `RESOURCE_RECONCILIATION.md`
