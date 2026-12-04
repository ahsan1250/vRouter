use anyhow::Result;
use chrono::Utc;
use serde_json::{json, Map, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

#[derive(Debug)]
pub struct HostInventory {
    pub platform: Value,
    pub cpu: Value,
    pub memory: Value,
    pub hugepages: Value,
    pub storage: Vec<Value>,
    pub nics: Vec<Value>,
    pub discovery_errors: Vec<String>,
}

fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

fn parse_u64(path: &Path) -> Option<u64> {
    read_trim(path)?.parse().ok()
}

#[derive(Debug, Clone)]
struct EthtoolDriverInfo {
    driver: String,
    version: String,
    firmware_version: String,
    bus_info: String,
}

#[repr(C)]
struct IfreqEthtool {
    name: [std::os::raw::c_char; 16],
    data: *mut std::ffi::c_void,
}

#[repr(C)]
struct EthtoolDrvinfo {
    cmd: u32,
    driver: [std::os::raw::c_char; 32],
    version: [std::os::raw::c_char; 32],
    fw_version: [std::os::raw::c_char; 32],
    bus_info: [std::os::raw::c_char; 32],
    erom_version: [std::os::raw::c_char; 32],
    reserved2: [u8; 12],
    n_priv_flags: u32,
    n_stats: u32,
    testinfo_len: u32,
    eedump_len: u32,
    regdump_len: u32,
}

unsafe extern "C" {
    fn socket(domain: i32, socket_type: i32, protocol: i32) -> i32;
    fn ioctl(fd: i32, request: u64, ...) -> i32;
    fn close(fd: i32) -> i32;
}

fn fixed_c_string(value: &[std::os::raw::c_char]) -> String {
    let bytes: Vec<u8> = value
        .iter()
        .take_while(|&&byte| byte != 0)
        .map(|&byte| byte as u8)
        .collect();
    String::from_utf8_lossy(&bytes).trim().to_owned()
}

fn ethtool_driver_info(ifname: &str) -> Option<EthtoolDriverInfo> {
    use std::os::raw::c_char;

    const AF_INET: i32 = 2;
    const SOCK_DGRAM: i32 = 2;
    const SIOCETHTOOL: u64 = 0x8946;
    const ETHTOOL_GDRVINFO: u32 = 0x0000_0003;
    const IFNAMSIZ: usize = 16;

    let name_bytes = ifname.as_bytes();
    if name_bytes.is_empty() || name_bytes.len() >= IFNAMSIZ || name_bytes.contains(&0) {
        return None;
    }

    let fd = unsafe { socket(AF_INET, SOCK_DGRAM, 0) };
    if fd < 0 {
        return None;
    }

    let mut info: EthtoolDrvinfo = unsafe { std::mem::zeroed() };
    info.cmd = ETHTOOL_GDRVINFO;
    let mut ifr = IfreqEthtool {
        name: [0 as c_char; IFNAMSIZ],
        data: (&mut info as *mut EthtoolDrvinfo).cast(),
    };
    for (dst, src) in ifr.name.iter_mut().zip(name_bytes.iter()) {
        *dst = *src as c_char;
    }

    let rc = unsafe { ioctl(fd, SIOCETHTOOL, &mut ifr) };
    unsafe {
        close(fd);
    }
    if rc != 0 {
        return None;
    }

    Some(EthtoolDriverInfo {
        driver: fixed_c_string(&info.driver),
        version: fixed_c_string(&info.version),
        firmware_version: fixed_c_string(&info.fw_version),
        bus_info: fixed_c_string(&info.bus_info),
    })
}

fn parse_hex_id(path: &Path) -> Option<String> {
    let raw = read_trim(path)?;
    let value = raw.strip_prefix("0x").unwrap_or(&raw);
    u16::from_str_radix(value, 16)
        .ok()
        .map(|v| format!("{v:04x}"))
}

fn pci_generation(gtps: f64) -> Option<u64> {
    if gtps >= 63.0 {
        Some(6)
    } else if gtps >= 31.0 {
        Some(5)
    } else if gtps >= 15.0 {
        Some(4)
    } else if gtps >= 7.5 {
        Some(3)
    } else if gtps >= 5.0 {
        Some(2)
    } else if gtps >= 2.5 {
        Some(1)
    } else {
        None
    }
}

fn pcie_fields(
    path: &Path,
    prefix: &str,
    speed_file: &str,
    width_file: &str,
) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(raw) = read_trim(&path.join(speed_file)) {
        if let Some(first) = raw
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<f64>().ok())
        {
            if let Some(generation) = pci_generation(first) {
                out.insert(format!("{prefix}_generation"), json!(generation));
            }
        }
    }
    if let Some(width) = parse_u64(&path.join(width_file)) {
        if width > 0 {
            out.insert(format!("{prefix}_lanes"), json!(width));
        }
    }
    out
}

fn read_dmi(sysfs: &Path) -> Value {
    let dmi = sysfs.join("class/dmi/id");
    let mut value = Map::new();
    for (field, file) in [
        ("vendor", "sys_vendor"),
        ("product_name", "product_name"),
        ("product_sku", "product_sku"),
        ("bios_version", "bios_version"),
        ("board_name", "board_name"),
        ("chassis_name", "chassis_name"),
    ] {
        if let Some(v) = read_trim(&dmi.join(file)) {
            if v != "To Be Filled By O.E.M." && v != "Default string" {
                value.insert(field.to_owned(), json!(v));
            }
        }
    }
    Value::Object(value)
}

fn parse_cpu_list(text: &str) -> Vec<u64> {
    let mut cpus = BTreeSet::new();
    for part in text.trim().split(',').filter(|s| !s.is_empty()) {
        if let Some((start, end)) = part.split_once('-') {
            if let (Ok(a), Ok(b)) = (start.parse::<u64>(), end.parse::<u64>()) {
                if b >= a && b - a < 1_000_000 {
                    for cpu in a..=b {
                        cpus.insert(cpu);
                    }
                }
            }
        } else if let Ok(cpu) = part.parse::<u64>() {
            cpus.insert(cpu);
        }
    }
    cpus.into_iter().collect()
}

fn cpu_inventory(sysfs: &Path, proc_root: &Path) -> Value {
    let cpu_root = sysfs.join("devices/system/cpu");
    let mut cores_by_socket: BTreeMap<u64, BTreeSet<(u64, u64)>> = BTreeMap::new();
    let mut logical_by_socket: BTreeMap<u64, u64> = BTreeMap::new();
    let mut socket_model = String::new();
    let mut cpu_flags = BTreeSet::new();

    if let Ok(entries) = fs::read_dir(&cpu_root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let Some(id) = name.strip_prefix("cpu").and_then(|s| s.parse::<u64>().ok()) else {
                continue;
            };
            let topology = entry.path().join("topology");
            let package = parse_u64(&topology.join("physical_package_id")).unwrap_or(0);
            let core = parse_u64(&topology.join("core_id")).unwrap_or(id);
            cores_by_socket
                .entry(package)
                .or_default()
                .insert((package, core));
            *logical_by_socket.entry(package).or_default() += 1;
        }
    }

    if let Ok(text) = fs::read_to_string(proc_root.join("cpuinfo")) {
        for line in text.lines() {
            if socket_model.is_empty() {
                if let Some((key, value)) = line.split_once(':') {
                    if key.trim() == "model name" {
                        socket_model = value.trim().to_owned();
                    }
                }
            }
            if let Some((key, value)) = line.split_once(':') {
                if key.trim() == "flags" || key.trim() == "Features" {
                    cpu_flags.extend(value.split_whitespace().map(str::to_owned));
                }
            }
        }
    }

    let sockets: Vec<Value> = cores_by_socket
        .iter()
        .map(|(socket, cores)| {
            json!({
                "socket_id": socket,
                "model": socket_model,
                "physical_cores": cores.len(),
                "logical_cpus": logical_by_socket.get(socket).copied().unwrap_or(0),
                "numa_nodes": []
            })
        })
        .collect();
    let physical_cores: usize = cores_by_socket.values().map(BTreeSet::len).sum();
    let logical_cpus: u64 = logical_by_socket.values().sum();
    let mut numa_nodes = Vec::new();
    let node_root = sysfs.join("devices/system/node");
    if let Ok(entries) = fs::read_dir(&node_root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let Some(node_id) = name
                .strip_prefix("node")
                .and_then(|s| s.parse::<u64>().ok())
            else {
                continue;
            };
            let node_path = entry.path();
            let cpus = read_trim(&node_path.join("cpulist"))
                .map(|s| parse_cpu_list(&s))
                .unwrap_or_default();
            let memory_bytes = read_trim(&node_path.join("meminfo"))
                .and_then(|text| {
                    text.split_whitespace()
                        .collect::<Vec<_>>()
                        .windows(3)
                        .find_map(|w| {
                            if w[0].ends_with("MemTotal:") {
                                w[1].parse::<u64>().ok().map(|kb| kb * 1024)
                            } else {
                                None
                            }
                        })
                })
                .unwrap_or(0);
            let mut node =
                json!({"node_id": node_id, "cpu_ids": cpus, "memory_bytes": memory_bytes});
            if let Some(obj) = node.as_object_mut() {
                for (size, label) in [("hugepages-1048576kB", "1g"), ("hugepages-2048kB", "2m")] {
                    let hp = node_path.join("hugepages").join(size);
                    let total = parse_u64(&hp.join("nr_hugepages")).unwrap_or(0);
                    let free = parse_u64(&hp.join("free_hugepages")).unwrap_or(0);
                    obj.insert(format!("hugepages_{label}_total"), json!(total));
                    obj.insert(format!("hugepages_{label}_free"), json!(free));
                }
            }
            numa_nodes.push(node);
        }
    }
    let arch = std::env::consts::ARCH;
    json!({
        "architecture": arch,
        "model": socket_model,
        "socket_count": sockets.len(),
        "sockets": sockets,
        "physical_cores": physical_cores,
        "logical_cpus": logical_cpus,
        "threads_per_core": if physical_cores > 0 { logical_cpus / physical_cores as u64 } else { 0 },
        "numa_nodes": numa_nodes,
        "cpu_flags": cpu_flags.into_iter().collect::<Vec<_>>()
    })
}

fn memory_inventory(proc_root: &Path, sysfs: &Path) -> (Value, Value) {
    let mut total_bytes = 0u64;
    if let Some(meminfo) = read_trim(&proc_root.join("meminfo")) {
        for line in meminfo.lines() {
            if let Some(value) = line.strip_prefix("MemTotal:") {
                total_bytes = value
                    .split_whitespace()
                    .next()
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(0)
                    * 1024;
                break;
            }
        }
    }
    let mut numa_memory = Vec::new();
    let node_root = sysfs.join("devices/system/node");
    if let Ok(entries) = fs::read_dir(node_root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let Some(node_id) = name
                .strip_prefix("node")
                .and_then(|s| s.parse::<u64>().ok())
            else {
                continue;
            };
            let memory_bytes = read_trim(&entry.path().join("meminfo"))
                .and_then(|text| {
                    text.split_whitespace()
                        .collect::<Vec<_>>()
                        .windows(3)
                        .find_map(|w| {
                            if w[0].ends_with("MemTotal:") {
                                w[1].parse::<u64>().ok().map(|kb| kb * 1024)
                            } else {
                                None
                            }
                        })
                })
                .unwrap_or(0);
            numa_memory.push(json!({"node_id": node_id, "memory_bytes": memory_bytes, "dimm_count": 0, "memory_channels": 0}));
        }
    }
    let memory = json!({"total_bytes": total_bytes, "numa_nodes": numa_memory});
    let hp_root = sysfs.join("kernel/mm/hugepages");
    let hugepages = json!({
        "size_1g": parse_u64(&hp_root.join("hugepages-1048576kB/nr_hugepages")).unwrap_or(0),
        "free_1g": parse_u64(&hp_root.join("hugepages-1048576kB/free_hugepages")).unwrap_or(0),
        "size_2m": parse_u64(&hp_root.join("hugepages-2048kB/nr_hugepages")).unwrap_or(0),
        "free_2m": parse_u64(&hp_root.join("hugepages-2048kB/free_hugepages")).unwrap_or(0)
    });
    (memory, hugepages)
}

fn storage_inventory(sysfs: &Path) -> Vec<Value> {
    let mut storage = Vec::new();
    let root = sysfs.join("block");
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("loop") || name.starts_with("ram") || name.starts_with("fd") {
                continue;
            }
            let path = entry.path();
            let sectors = parse_u64(&path.join("size")).unwrap_or(0);
            let model =
                read_trim(&path.join("device/model")).unwrap_or_else(|| "unknown".to_owned());
            let rotational = read_trim(&path.join("queue/rotational")).unwrap_or_default();
            let media_type = match rotational.as_str() {
                "0" => "non-rotational",
                "1" => "rotational",
                _ => "unknown",
            };
            storage.push(json!({"device": name, "model": model, "size_bytes": sectors.saturating_mul(512), "media_type": media_type}));
        }
    }
    storage.sort_by(|a, b| a["device"].as_str().cmp(&b["device"].as_str()));
    storage
}

fn nic_inventory(sysfs: &Path, errors: &mut Vec<String>) -> Vec<Value> {
    let mut nics = Vec::new();
    let root = sysfs.join("bus/pci/devices");
    let entries = match fs::read_dir(&root) {
        Ok(v) => v,
        Err(e) => {
            errors.push(format!("PCI inventory unavailable: {e}"));
            return nics;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let class = read_trim(&path.join("class")).unwrap_or_default();
        if !class.starts_with("0x02") {
            continue;
        }
        let bdf = entry.file_name().to_string_lossy().to_string();
        let vendor_id = parse_hex_id(&path.join("vendor")).unwrap_or_default();
        let device_id = parse_hex_id(&path.join("device")).unwrap_or_default();
        let subsystem_vendor = parse_hex_id(&path.join("subsystem_vendor")).unwrap_or_default();
        let subsystem_device = parse_hex_id(&path.join("subsystem_device")).unwrap_or_default();
        if vendor_id.is_empty() || device_id.is_empty() {
            errors.push(format!("{bdf}: incomplete PCI identity"));
        }
        let vendor = match vendor_id.as_str() {
            "8086" => "Intel",
            "15b3" => "NVIDIA",
            _ => "Unknown",
        };
        let model = format!("PCI Ethernet controller {vendor_id}:{device_id}");
        let driver = fs::read_link(path.join("driver"))
            .ok()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()));
        let driver_version = driver
            .as_deref()
            .and_then(|name| read_trim(&sysfs.join("module").join(name).join("version")));
        let function_type = if path.join("physfn").exists() {
            "virtual_function"
        } else if fs::read_dir(&path).ok().is_some_and(|entries| {
            entries
                .flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("virtfn"))
        }) {
            "physical_function"
        } else {
            "unknown"
        };
        let parent_bdf = fs::read_link(path.join("physfn"))
            .ok()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()));
        let binding = match driver.as_deref() {
            Some("vfio-pci") => "vfio-pci",
            Some("uio_pci_generic") | Some("igb_uio") => "uio",
            Some("mlx5_core") => "mlx5-bifurcated",
            Some(_) => "kernel-netdev",
            None => "unknown",
        };
        let numa = read_trim(&path.join("numa_node"))
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|n| *n >= 0);
        let pci_identity_known = !vendor_id.is_empty()
            && !device_id.is_empty()
            && !subsystem_vendor.is_empty()
            && !subsystem_device.is_empty();
        let mut observation_sources = vec![format!("sysfs:bus/pci/devices/{bdf}")];
        let mut nic = json!({
            "vendor": vendor,
            "model": model,
            "pci_bdf": bdf,
            "pci_vendor_id": vendor_id,
            "pci_device_id": device_id,
            "pci_subsystem_vendor_id": subsystem_vendor,
            "pci_subsystem_device_id": subsystem_device,
            "function_type": function_type,
            "pci_identity_known": pci_identity_known,
            "numa_node_known": numa.is_some(),
            "port_count": 1,
            "supported_port_speeds_gbps": [],
            "negotiated_port_speeds_gbps": [],
            "dpdk_pmd": "unknown",
            "binding_mode": binding,
            "kernel_driver": driver.unwrap_or_else(|| "unbound".to_owned()),
            "support_status": "unvalidated",
            "support_reasons": ["Host preflight has no VPP/DPDK runtime tuple; exact signed matrix matching is not performed in host-only mode."],
            "observed_at": Utc::now().to_rfc3339(),
            "ports": []
        });
        if let Some(n) = numa {
            nic["numa_node"] = json!(n);
        }
        if let Some(version) = driver_version {
            nic["driver_version"] = json!(version);
        }
        if let Some(parent) = parent_bdf {
            nic["parent_pci_bdf"] = json!(parent);
        }
        let mut pcie = pcie_fields(&path, "pcie_max", "max_link_speed", "max_link_width");
        pcie.extend(pcie_fields(
            &path,
            "pcie_negotiated",
            "current_link_speed",
            "current_link_width",
        ));
        let pcie_link_known = pcie.contains_key("pcie_negotiated_generation")
            && pcie.contains_key("pcie_negotiated_lanes");
        nic["pcie_link_known"] = json!(pcie_link_known);
        for (k, v) in pcie {
            nic[k] = v;
        }

        let net_root = path.join("net");
        let mut ports = Vec::new();
        if let Ok(net_entries) = fs::read_dir(net_root) {
            for net in net_entries.flatten() {
                let ifname = net.file_name().to_string_lossy().to_string();
                let net_path = sysfs.join("class/net").join(&ifname);
                let operstate =
                    read_trim(&net_path.join("operstate")).unwrap_or_else(|| "unknown".to_owned());
                let link_state_known = matches!(
                    operstate.as_str(),
                    "up" | "down" | "lowerlayerdown" | "dormant" | "notpresent"
                );
                let speed_mbps = read_trim(&net_path.join("speed"))
                    .and_then(|s| s.parse::<u64>().ok())
                    .filter(|v| *v > 0);
                // ETHTOOL_GDRVINFO is a structured kernel ioctl, not parsed CLI output.
                // VFIO-bound devices or drivers without this ioctl remain explicitly unknown.
                let ethtool_info = ethtool_driver_info(&ifname);
                observation_sources.push(format!("sysfs:class/net/{ifname}"));
                let mut port = json!({
                    "port_index": ports.len(),
                    "linux_netdev": ifname,
                    "operstate": operstate,
                    "link_state_known": link_state_known,
                    "ethtool_driver_info_known": ethtool_info.is_some(),
                    "current_speed_known": speed_mbps.is_some(),
                    "queues_known": false,
                    "fec_known": false,
                    "link_up": operstate == "up",
                    "supported_speeds_gbps": [],
                    "support_status": "unvalidated",
                    "support_reasons": ["Host sysfs does not provide the full DPDK port capability set."]
                });
                if let Some(info) = ethtool_info {
                    if !info.driver.is_empty() {
                        port["kernel_driver"] = json!(info.driver);
                    }
                    if !info.version.is_empty() {
                        port["driver_version"] = json!(info.version);
                    }
                    if !info.firmware_version.is_empty() {
                        port["firmware_version"] = json!(info.firmware_version);
                    }
                    if !info.bus_info.is_empty() {
                        port["bus_info"] = json!(info.bus_info);
                    }
                }
                if let Some(dev_port) = parse_u64(&net_path.join("dev_port")) {
                    port["dev_port"] = json!(dev_port);
                }
                if let Some(value) = read_trim(&net_path.join("phys_port_name")) {
                    port["phys_port_name"] = json!(value);
                }
                if let Some(value) = read_trim(&net_path.join("phys_switch_id")) {
                    port["phys_switch_id"] = json!(value);
                }
                if let Some(speed) = speed_mbps {
                    port["current_speed_gbps"] = json!((speed + 500) / 1000);
                }
                if let Some(mtu) = parse_u64(&net_path.join("mtu")) {
                    port["mtu_max"] = json!(mtu);
                }
                ports.push(port);
            }
        }
        if ports.is_empty() {
            ports.push(json!({"port_index":0,"link_up":false,"link_state_known":false,"current_speed_known":false,"queues_known":false,"fec_known":false,"supported_speeds_gbps":[],"support_status":"unvalidated","support_reasons":["No kernel netdev is currently associated with this PCI function; VPP runtime inventory may provide the port facts."]}));
        }
        observation_sources.sort();
        observation_sources.dedup();
        nic["observation_sources"] = json!(observation_sources);
        nic["port_count"] = json!(ports.len());
        nic["ports"] = json!(ports);
        if let Some(driver) = nic["kernel_driver"].as_str() {
            if driver == "ice" {
                nic["support_reasons"] = json!(["Intel ICE firmware/NVM/DDP and DPDK PMD tuple not yet observed by host-only discovery."]);
            }
        }
        nics.push(nic);
    }
    nics.sort_by(|a, b| a["pci_bdf"].as_str().cmp(&b["pci_bdf"].as_str()));
    nics
}

pub fn discover(sysfs_root: &Path, proc_root: &Path) -> Result<HostInventory> {
    if !sysfs_root.exists() {
        anyhow::bail!("sysfs root does not exist: {}", sysfs_root.display());
    }
    let mut errors = Vec::new();
    let nics = nic_inventory(sysfs_root, &mut errors);
    if nics.is_empty() {
        anyhow::bail!("no PCI Ethernet controller was discovered; host preflight cannot admit a dataplane device");
    }
    let (memory, hugepages) = memory_inventory(proc_root, sysfs_root);
    Ok(HostInventory {
        platform: read_dmi(sysfs_root),
        cpu: cpu_inventory(sysfs_root, proc_root),
        memory,
        hugepages,
        storage: storage_inventory(sysfs_root),
        nics,
        discovery_errors: errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_cpu_ranges_deterministically() {
        assert_eq!(parse_cpu_list("0-3,8,10-11"), vec![0, 1, 2, 3, 8, 10, 11]);
    }

    #[test]
    fn synthetic_host_inventory_is_schema_valid_and_fail_closed() {
        use crate::matrix::MatrixMetadata;
        use crate::snapshot::{build_host_snapshot, validate_snapshot};
        use serde_json::Value;

        let sys = tempdir().unwrap();
        let proc_root = tempdir().unwrap();
        let pci = sys.path().join("bus/pci/devices/0000:01:00.0");
        fs::create_dir_all(&pci).unwrap();
        for (name, value) in [
            ("class", "0x020000"),
            ("vendor", "0x8086"),
            ("device", "0x1234"),
            ("subsystem_vendor", "0x8086"),
            ("subsystem_device", "0x0001"),
            ("numa_node", "0"),
            ("max_link_speed", "16.0 GT/s PCIe"),
            ("max_link_width", "16"),
            ("current_link_speed", "16.0 GT/s PCIe"),
            ("current_link_width", "16"),
        ] {
            fs::write(pci.join(name), value).unwrap();
        }
        let driver = sys.path().join("bus/pci/drivers/ice");
        fs::create_dir_all(&driver).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&driver, pci.join("driver")).unwrap();

        let net = pci.join("net/eth0");
        fs::create_dir_all(&net).unwrap();
        let net_class = sys.path().join("class/net/eth0");
        fs::create_dir_all(&net_class).unwrap();
        for (name, value) in [
            ("operstate", "up"),
            ("speed", "10000"),
            ("mtu", "9000"),
            ("dev_port", "0"),
        ] {
            fs::write(net_class.join(name), value).unwrap();
        }

        let cpu = sys.path().join("devices/system/cpu/cpu0/topology");
        fs::create_dir_all(&cpu).unwrap();
        fs::write(cpu.join("physical_package_id"), "0").unwrap();
        fs::write(cpu.join("core_id"), "0").unwrap();
        let node = sys.path().join("devices/system/node/node0");
        fs::create_dir_all(&node).unwrap();
        fs::write(node.join("cpulist"), "0").unwrap();
        fs::write(node.join("meminfo"), "Node 0 MemTotal: 1024 kB").unwrap();
        fs::write(proc_root.path().join("meminfo"), "MemTotal: 2048 kB").unwrap();
        fs::write(
            proc_root.path().join("cpuinfo"),
            "model name : Fixture CPU\nflags : sse avx2",
        )
        .unwrap();

        let inventory = discover(sys.path(), proc_root.path()).unwrap();
        assert_eq!(inventory.nics.len(), 1);
        assert_eq!(inventory.nics[0]["support_status"], "unvalidated");
        assert_eq!(inventory.nics[0]["ports"][0]["link_up"], true);

        let schema_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/01-architecture/hwcaps-v1.schema.json");
        let schema: Value = serde_json::from_slice(&fs::read(schema_path).unwrap()).unwrap();
        let snapshot = build_host_snapshot(inventory, 1, MatrixMetadata::not_installed());
        validate_snapshot(&schema, &snapshot).unwrap();
    }

    #[test]
    fn ignores_non_ethernet_pci_functions() {
        let dir = tempdir().unwrap();
        let root = dir.path().join("bus/pci/devices");
        fs::create_dir_all(root.join("0000:01:00.0")).unwrap();
        fs::write(root.join("0000:01:00.0/class"), "0x030000").unwrap();
        let mut errors = vec![];
        assert!(nic_inventory(dir.path(), &mut errors).is_empty());
    }
}
