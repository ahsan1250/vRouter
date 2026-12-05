//! Read-only sysfs/procfs host discovery.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use vrouter_common::{error_codes, ErrorCode, PciBdf};

use crate::collectors::{collect_devlink, collect_ethtool};
use crate::command::CommandRunner;
use crate::fs::FsProvider;
use crate::model::{
    BindingMode, CpuSocket, CpuTopology, DpdkPmd, FunctionType, MemoryTopology, NumaMemory,
    NumaNodeCapability, PlatformIdentity,
};

/// Netdev facts observed in sysfs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NetdevInventory {
    /// Interface name.
    pub ifname: String,
    /// Ifindex.
    pub ifindex: Option<u32>,
    /// Port index from `dev_port`.
    pub dev_port: Option<u32>,
    /// Physical port name.
    pub phys_port_name: Option<String>,
    /// MTU.
    pub mtu: Option<u32>,
    /// Operstate.
    pub operstate: Option<String>,
    /// Speed in Mbps.
    pub speed_mbps: Option<u32>,
    /// Duplex.
    pub duplex: Option<String>,
}

/// PCI NIC facts observed in sysfs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NicInventory {
    /// PCI BDF.
    pub bdf: PciBdf,
    /// Vendor ID without `0x`.
    pub vendor_id: String,
    /// Device ID without `0x`.
    pub device_id: String,
    /// Subsystem vendor ID.
    pub subsystem_vendor_id: Option<String>,
    /// Subsystem device ID.
    pub subsystem_device_id: Option<String>,
    /// PCI class.
    pub class: String,
    /// NUMA node.
    pub numa_node: Option<u32>,
    /// Maximum PCIe generation.
    pub pcie_max_generation: Option<u32>,
    /// Maximum PCIe lanes.
    pub pcie_max_lanes: Option<u32>,
    /// Negotiated PCIe generation.
    pub pcie_negotiated_generation: Option<u32>,
    /// Negotiated PCIe lanes.
    pub pcie_negotiated_lanes: Option<u32>,
    /// Kernel driver.
    pub driver: Option<String>,
    /// Driver version.
    pub driver_version: Option<String>,
    /// Firmware version.
    pub firmware_version: Option<String>,
    /// NVM version.
    pub nvm_version: Option<String>,
    /// DDP package version.
    pub ddp_version: Option<String>,
    /// IOMMU group.
    pub iommu_group: Option<String>,
    /// Function role.
    pub function_type: FunctionType,
    /// Parent PF BDF.
    pub parent_pci_bdf: Option<String>,
    /// DPDK PMD inferred from the kernel driver.
    pub pmd: DpdkPmd,
    /// Binding mode inferred from the kernel driver.
    pub binding_mode: BindingMode,
    /// Netdevs attached to this PCI function.
    pub netdevs: Vec<NetdevInventory>,
}

/// Host inventory produced by phase A.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HostInventory {
    /// Platform identity.
    pub platform: PlatformIdentity,
    /// CPU topology.
    pub cpu: CpuTopology,
    /// Memory topology.
    pub memory: MemoryTopology,
    /// Global hugepages.
    pub hugepages: BTreeMap<String, u64>,
    /// NICs.
    pub nics: Vec<NicInventory>,
    /// Non-fatal discovery errors.
    pub discovery_errors: Vec<String>,
}

/// Fatal probe failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProbeError {
    /// The required inventory root is missing or unreadable.
    #[error("hardware inventory incomplete or unreadable: {0}")]
    Inventory(String),
}

impl ProbeError {
    /// Returns the registered error code.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        error_codes::VR_HW_1105
    }
}

/// Read-only host probe.
pub struct Probe<'a> {
    fs: &'a dyn FsProvider,
    netlink: bool,
    commands: Option<&'a dyn CommandRunner>,
}

impl<'a> Probe<'a> {
    /// Creates a sysfs/procfs probe over a filesystem view.
    #[must_use]
    pub const fn new(fs: &'a dyn FsProvider) -> Self {
        Self {
            fs,
            netlink: false,
            commands: None,
        }
    }

    /// Creates a probe that also enriches links through rtnetlink.
    #[must_use]
    pub const fn with_netlink(fs: &'a dyn FsProvider) -> Self {
        Self {
            fs,
            netlink: true,
            commands: None,
        }
    }

    /// Creates a probe with optional ethtool/devlink collectors.
    #[must_use]
    pub const fn with_collectors(fs: &'a dyn FsProvider, commands: &'a dyn CommandRunner) -> Self {
        Self {
            fs,
            netlink: false,
            commands: Some(commands),
        }
    }

    /// Creates a probe with rtnetlink enrichment and optional collectors.
    #[must_use]
    pub const fn with_netlink_and_collectors(
        fs: &'a dyn FsProvider,
        commands: &'a dyn CommandRunner,
    ) -> Self {
        Self {
            fs,
            netlink: true,
            commands: Some(commands),
        }
    }

    /// Discovers platform, CPU, NUMA, memory, hugepage and PCI/NIC facts.
    pub fn inventory(&self) -> Result<HostInventory, ProbeError> {
        let mut discovery_errors = Vec::new();
        let platform = self.platform();
        let numa_nodes = self.numa_nodes(&mut discovery_errors);
        let cpu = self.cpu(&mut discovery_errors, &numa_nodes);
        let (memory, hugepages) = self.memory(&mut discovery_errors, &numa_nodes);
        let nics = self.nics(&mut discovery_errors)?;
        Ok(HostInventory {
            platform,
            cpu,
            memory,
            hugepages,
            nics,
            discovery_errors,
        })
    }

    fn platform(&self) -> PlatformIdentity {
        PlatformIdentity {
            vendor: read_optional(self.fs, "/sys/class/dmi/id/sys_vendor"),
            product_name: read_optional(self.fs, "/sys/class/dmi/id/product_name"),
            model: read_optional(self.fs, "/sys/class/dmi/id/product_name"),
            product_sku: read_optional(self.fs, "/sys/class/dmi/id/product_sku"),
            bios_version: read_optional(self.fs, "/sys/class/dmi/id/bios_version"),
            board_name: read_optional(self.fs, "/sys/class/dmi/id/board_name"),
            chassis_name: read_optional(self.fs, "/sys/class/dmi/id/chassis_name"),
        }
    }

    fn cpu(
        &self,
        discovery_errors: &mut Vec<String>,
        numa_nodes: &[NumaNodeCapability],
    ) -> CpuTopology {
        let online = read_optional(self.fs, "/sys/devices/system/cpu/online")
            .map(|value| parse_cpu_list(&value))
            .filter(|cpus| !cpus.is_empty())
            .unwrap_or_else(|| self.cpu_ids_from_directories(discovery_errors));
        let cpuinfo = self
            .fs
            .read_to_string(Path::new("/proc/cpuinfo"))
            .unwrap_or_default();
        let model = cpuinfo.lines().find_map(|line| {
            line.strip_prefix("model name")
                .and_then(|rest| rest.split_once(':'))
                .map(|(_, value)| value.trim().to_owned())
        });
        let flags = cpuinfo
            .lines()
            .find_map(|line| {
                line.strip_prefix("flags")
                    .and_then(|rest| rest.split_once(':'))
                    .map(|(_, value)| {
                        value
                            .split_whitespace()
                            .map(ToOwned::to_owned)
                            .collect::<Vec<_>>()
                    })
            })
            .unwrap_or_default();
        let base_mhz = cpuinfo.lines().find_map(|line| {
            line.strip_prefix("cpu MHz")
                .and_then(|rest| rest.split_once(':'))
                .and_then(|(_, value)| value.trim().parse::<f64>().ok())
                .map(|value| value as u32)
        });

        let mut packages: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        for cpu in &online {
            let base = format!("/sys/devices/system/cpu/cpu{cpu}/topology");
            let package = read_optional(self.fs, format!("{base}/physical_package_id"))
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(0);
            let core = read_optional(self.fs, format!("{base}/core_id"))
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(*cpu);
            packages.entry(package).or_default().insert(core);
        }
        let physical_cores: u32 = packages.values().map(|cores| cores.len() as u32).sum();
        let logical_cpus = u32::try_from(online.len()).unwrap_or(u32::MAX);
        let socket_count = u32::try_from(packages.len()).unwrap_or(0);
        let mut sockets = Vec::new();
        for (socket_id, cores) in packages {
            let attached_nodes: Vec<u32> = numa_nodes
                .iter()
                .filter(|node| {
                    node.cpu_ids.iter().any(|cpu| {
                        let package = read_optional(
                            self.fs,
                            format!(
                                "/sys/devices/system/cpu/cpu{cpu}/topology/physical_package_id"
                            ),
                        )
                        .and_then(|value| value.parse::<u32>().ok());
                        package == Some(socket_id)
                    })
                })
                .map(|node| node.node_id)
                .collect();
            sockets.push(CpuSocket {
                socket_id,
                model: model.clone(),
                microcode: read_optional(self.fs, "/sys/devices/system/cpu/microcode/version"),
                physical_cores: u32::try_from(cores.len()).unwrap_or(0),
                logical_cpus: u32::try_from(
                    online
                        .iter()
                        .filter(|cpu| {
                            read_optional(
                                self.fs,
                                format!(
                                    "/sys/devices/system/cpu/cpu{cpu}/topology/physical_package_id"
                                ),
                            )
                            .and_then(|value| value.parse::<u32>().ok())
                                == Some(socket_id)
                        })
                        .count(),
                )
                .unwrap_or(0),
                numa_nodes: attached_nodes,
                core_ids: cores.into_iter().collect(),
            });
        }
        let threads_per_core = logical_cpus.checked_div(physical_cores).unwrap_or(0);
        CpuTopology {
            architecture: std::env::consts::ARCH.to_owned(),
            arch: Some(std::env::consts::ARCH.to_owned()),
            model,
            microcode: read_optional(self.fs, "/sys/devices/system/cpu/microcode/version"),
            socket_count,
            sockets,
            physical_cores,
            physical_cores_per_socket: physical_cores.checked_div(socket_count).unwrap_or(0),
            logical_cpus,
            threads: logical_cpus,
            threads_per_core,
            base_mhz,
            numa_nodes: numa_nodes.to_vec(),
            flags,
        }
    }

    fn cpu_ids_from_directories(&self, discovery_errors: &mut Vec<String>) -> Vec<u32> {
        match self.fs.read_dir(Path::new("/sys/devices/system/cpu")) {
            Ok(entries) => entries
                .into_iter()
                .filter_map(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .and_then(|name| name.strip_prefix("cpu"))
                        .and_then(|index| index.parse::<u32>().ok())
                })
                .collect(),
            Err(error) => {
                discovery_errors.push(format!("{}: {error}", error_codes::VR_HW_1105));
                Vec::new()
            }
        }
    }

    fn numa_nodes(&self, discovery_errors: &mut Vec<String>) -> Vec<NumaNodeCapability> {
        let mut nodes = Vec::new();
        let entries = match self.fs.read_dir(Path::new("/sys/devices/system/node")) {
            Ok(entries) => entries,
            Err(error) => {
                discovery_errors.push(format!("{}: {error}", error_codes::VR_HW_1203));
                return nodes;
            }
        };
        for entry in entries {
            let Some(name) = entry.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            let Some(node_id) = name.strip_prefix("node").and_then(|id| id.parse().ok()) else {
                continue;
            };
            let cpu_ids =
                read_optional(self.fs, format!("/sys/devices/system/node/{name}/cpulist"))
                    .map(|value| parse_cpu_list(&value))
                    .unwrap_or_default();
            let memory_bytes =
                read_optional(self.fs, format!("/sys/devices/system/node/{name}/meminfo"))
                    .and_then(|value| parse_meminfo_bytes(&value));
            let base = format!("/sys/devices/system/node/{name}/hugepages");
            nodes.push(NumaNodeCapability {
                node_id,
                cpu_ids,
                memory_bytes,
                hugepages_1g_total: read_u64(
                    self.fs,
                    format!("{base}/hugepages-1048576kB/nr_hugepages"),
                ),
                hugepages_1g_free: read_u64(
                    self.fs,
                    format!("{base}/hugepages-1048576kB/free_hugepages"),
                ),
                hugepages_2m_total: read_u64(
                    self.fs,
                    format!("{base}/hugepages-2048kB/nr_hugepages"),
                ),
                hugepages_2m_free: read_u64(
                    self.fs,
                    format!("{base}/hugepages-2048kB/free_hugepages"),
                ),
            });
        }
        nodes.sort_by_key(|node| node.node_id);
        nodes
    }

    fn memory(
        &self,
        discovery_errors: &mut Vec<String>,
        numa_nodes: &[NumaNodeCapability],
    ) -> (MemoryTopology, BTreeMap<String, u64>) {
        let meminfo = self
            .fs
            .read_to_string(Path::new("/proc/meminfo"))
            .unwrap_or_default();
        let total_bytes = parse_meminfo_bytes(&meminfo);
        let mut hugepages = BTreeMap::new();
        for (key, size) in [
            ("1g_total", "hugepages-1048576kB/nr_hugepages"),
            ("1g_free", "hugepages-1048576kB/free_hugepages"),
            ("2m_total", "hugepages-2048kB/nr_hugepages"),
            ("2m_free", "hugepages-2048kB/free_hugepages"),
        ] {
            if let Some(value) = read_u64(self.fs, format!("/sys/kernel/mm/hugepages/{size}")) {
                hugepages.insert(key.to_owned(), value);
            }
        }
        if hugepages.is_empty() {
            discovery_errors.push(format!(
                "{}: hugepage counters unavailable",
                error_codes::VR_HW_1105
            ));
        }
        let numa_memory = numa_nodes
            .iter()
            .filter_map(|node| {
                node.memory_bytes.map(|memory_bytes| NumaMemory {
                    node_id: node.node_id,
                    memory_bytes,
                    dimm_count: None,
                    memory_channels: None,
                })
            })
            .collect();
        (
            MemoryTopology {
                total_bytes,
                total_gb: total_bytes.map(|bytes| bytes as f64 / 1024.0 / 1024.0 / 1024.0),
                ecc: None,
                dimm_count: None,
                channels_per_socket: None,
                dimm_population: None,
                numa_nodes: numa_memory,
            },
            hugepages,
        )
    }

    fn nics(&self, discovery_errors: &mut Vec<String>) -> Result<Vec<NicInventory>, ProbeError> {
        let pci_root = Path::new("/sys/bus/pci/devices");
        if !self.fs.exists(pci_root) {
            return Err(ProbeError::Inventory(
                "/sys/bus/pci/devices is unavailable".to_owned(),
            ));
        }
        let netdevs = self.netdevs(discovery_errors);
        let entries = self
            .fs
            .read_dir(pci_root)
            .map_err(|error| ProbeError::Inventory(format!("/sys/bus/pci/devices: {error}")))?;
        let mut nics = Vec::new();
        for entry in entries {
            let Some(bdf) = entry
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| PciBdf::parse(name).ok())
            else {
                continue;
            };
            let class = read_optional(self.fs, entry.join("class")).unwrap_or_default();
            if !class.starts_with("0x02") {
                continue;
            }
            let Some(vendor_id) = read_hex_id(self.fs, entry.join("vendor")) else {
                discovery_errors.push(format!(
                    "{}: missing vendor for {bdf}",
                    error_codes::VR_HW_1105
                ));
                continue;
            };
            let Some(device_id) = read_hex_id(self.fs, entry.join("device")) else {
                discovery_errors.push(format!(
                    "{}: missing device for {bdf}",
                    error_codes::VR_HW_1105
                ));
                continue;
            };
            if vendor_id != "8086" && vendor_id != "15b3" {
                discovery_errors.push(format!(
                    "{}: unsupported vendor {vendor_id} for {bdf}",
                    error_codes::VR_HW_1103
                ));
                continue;
            }
            let driver = self
                .fs
                .read_link(&entry.join("driver"))
                .ok()
                .and_then(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .map(ToOwned::to_owned)
                });
            let Some(pmd) = driver.as_deref().and_then(pmd_for_driver) else {
                discovery_errors.push(format!(
                    "{}: no supported PMD for {bdf} driver {driver:?}",
                    error_codes::VR_HW_1103
                ));
                continue;
            };
            let binding_mode = binding_mode_for_driver(driver.as_deref());
            let mut driver_version = read_optional(self.fs, entry.join("driver/module/version"))
                .or_else(|| read_optional(self.fs, entry.join("driver/version")));
            let mut firmware_version = read_optional(self.fs, entry.join("firmware/version"));
            let mut nvm_version = read_optional(self.fs, entry.join("firmware/nvm_version"));
            let parent_pci_bdf = self
                .fs
                .read_link(&entry.join("physfn"))
                .ok()
                .and_then(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .map(ToOwned::to_owned)
                });
            let function_type = if parent_pci_bdf.is_some() {
                FunctionType::VirtualFunction
            } else {
                FunctionType::PhysicalFunction
            };
            let bdf_string = bdf.as_str().to_owned();
            let ports = netdevs.get(&bdf_string).cloned().unwrap_or_default();
            if let Some(commands) = self.commands {
                if let Some(ifname) = ports.first().map(|netdev| netdev.ifname.as_str()) {
                    let facts = collect_ethtool(commands, ifname);
                    if facts.driver_version.is_some() {
                        driver_version = facts.driver_version;
                    }
                    if facts.firmware_version.is_some() {
                        firmware_version = facts.firmware_version;
                    }
                    discovery_errors.extend(facts.reasons);
                }
                let facts = collect_devlink(commands, &bdf_string);
                if facts.firmware_version.is_some() {
                    firmware_version = facts.firmware_version;
                }
                if facts.nvm_version.is_some() {
                    nvm_version = facts.nvm_version;
                }
                discovery_errors.extend(facts.reasons);
            }
            nics.push(NicInventory {
                bdf,
                vendor_id,
                device_id,
                subsystem_vendor_id: read_hex_id(self.fs, entry.join("subsystem_vendor")),
                subsystem_device_id: read_hex_id(self.fs, entry.join("subsystem_device")),
                class,
                numa_node: read_u32(self.fs, entry.join("numa_node")),
                pcie_max_generation: read_optional(self.fs, entry.join("max_link_speed"))
                    .and_then(|value| pcie_generation(&value)),
                pcie_max_lanes: read_u32(self.fs, entry.join("max_link_width")),
                pcie_negotiated_generation: read_optional(
                    self.fs,
                    entry.join("current_link_speed"),
                )
                .and_then(|value| pcie_generation(&value)),
                pcie_negotiated_lanes: read_u32(self.fs, entry.join("current_link_width")),
                driver,
                driver_version,
                firmware_version,
                nvm_version,
                ddp_version: read_optional(self.fs, entry.join("ddp/version")),
                iommu_group: self
                    .fs
                    .read_link(&entry.join("iommu_group"))
                    .ok()
                    .and_then(|path| {
                        path.file_name()
                            .and_then(|name| name.to_str())
                            .map(ToOwned::to_owned)
                    }),
                function_type,
                parent_pci_bdf,
                pmd,
                binding_mode,
                netdevs: ports,
            });
        }
        nics.sort_by(|left, right| left.bdf.cmp(&right.bdf));
        Ok(nics)
    }

    fn netdevs(
        &self,
        discovery_errors: &mut Vec<String>,
    ) -> BTreeMap<String, Vec<NetdevInventory>> {
        let mut result: BTreeMap<String, Vec<NetdevInventory>> = BTreeMap::new();
        let entries = match self.fs.read_dir(Path::new("/sys/class/net")) {
            Ok(entries) => entries,
            Err(error) => {
                discovery_errors.push(format!("{}: {error}", error_codes::VR_HW_1105));
                return result;
            }
        };
        for entry in entries {
            let Some(ifname) = entry.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            let Some(device) = self.fs.read_link(&entry.join("device")).ok() else {
                continue;
            };
            let Some(bdf) = device
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| PciBdf::parse(name).ok())
            else {
                continue;
            };
            let netdev = NetdevInventory {
                ifname: ifname.to_owned(),
                ifindex: read_u32(self.fs, entry.join("ifindex")),
                dev_port: read_u32(self.fs, entry.join("dev_port")),
                phys_port_name: read_optional(self.fs, entry.join("phys_port_name")),
                mtu: read_u32(self.fs, entry.join("mtu")),
                operstate: read_optional(self.fs, entry.join("operstate")),
                speed_mbps: read_i64(self.fs, entry.join("speed"))
                    .and_then(|value| u32::try_from(value).ok()),
                duplex: read_optional(self.fs, entry.join("duplex")),
            };
            result
                .entry(bdf.as_str().to_owned())
                .or_default()
                .push(netdev);
        }
        if self.netlink {
            match crate::netlink::collect_links() {
                Ok(links) => {
                    for link in links {
                        for netdev in result.values_mut().flatten() {
                            if netdev.ifname == link.ifname {
                                netdev.ifindex = Some(link.ifindex);
                                netdev.mtu = link.mtu.or(netdev.mtu);
                                netdev.operstate =
                                    link.operstate.clone().or(netdev.operstate.take());
                                netdev.phys_port_name =
                                    link.phys_port_name.clone().or(netdev.phys_port_name.take());
                            }
                        }
                    }
                }
                Err(error) => discovery_errors.push(format!(
                    "{}: rtnetlink enrichment unavailable: {error}",
                    error_codes::VR_HW_1105
                )),
            }
        }
        for ports in result.values_mut() {
            ports.sort_by(|left, right| {
                left.dev_port
                    .cmp(&right.dev_port)
                    .then_with(|| left.ifname.cmp(&right.ifname))
            });
        }
        result
    }
}

fn read_optional(fs: &dyn FsProvider, path: impl AsRef<Path>) -> Option<String> {
    fs.read_to_string(path.as_ref())
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn read_hex_id(fs: &dyn FsProvider, path: impl AsRef<Path>) -> Option<String> {
    read_optional(fs, path).map(|value| value.trim_start_matches("0x").to_ascii_lowercase())
}

fn read_u64(fs: &dyn FsProvider, path: impl AsRef<Path>) -> Option<u64> {
    read_optional(fs, path.as_ref()).and_then(|value| value.parse().ok())
}

fn read_u32(fs: &dyn FsProvider, path: impl AsRef<Path>) -> Option<u32> {
    read_optional(fs, path.as_ref()).and_then(|value| value.parse().ok())
}

fn read_i64(fs: &dyn FsProvider, path: impl AsRef<Path>) -> Option<i64> {
    read_optional(fs, path.as_ref()).and_then(|value| value.parse().ok())
}

fn parse_meminfo_bytes(value: &str) -> Option<u64> {
    let line = value
        .lines()
        .find(|line| line.contains("MemTotal:"))
        .or_else(|| value.lines().next())?;
    let amount = line
        .split_once(':')?
        .1
        .split_whitespace()
        .next()?
        .parse::<u64>()
        .ok()?;
    Some(amount.saturating_mul(1024))
}

fn parse_cpu_list(value: &str) -> Vec<u32> {
    let mut cpus = BTreeSet::new();
    for part in value.trim().split(',') {
        if let Some((start, end)) = part.split_once('-') {
            if let (Ok(start), Ok(end)) = (start.parse::<u32>(), end.parse::<u32>()) {
                for cpu in start..=end {
                    cpus.insert(cpu);
                }
            }
        } else if let Ok(cpu) = part.parse::<u32>() {
            cpus.insert(cpu);
        }
    }
    cpus.into_iter().collect()
}

fn pcie_generation(value: &str) -> Option<u32> {
    let rate = value.split_whitespace().next()?.parse::<f64>().ok()?;
    match rate {
        value if (value - 2.5).abs() < f64::EPSILON => Some(1),
        value if (value - 5.0).abs() < f64::EPSILON => Some(2),
        value if (value - 8.0).abs() < f64::EPSILON => Some(3),
        value if (value - 16.0).abs() < f64::EPSILON => Some(4),
        value if (value - 32.0).abs() < f64::EPSILON => Some(5),
        value if (value - 64.0).abs() < f64::EPSILON => Some(6),
        _ => None,
    }
}

fn pmd_for_driver(driver: &str) -> Option<DpdkPmd> {
    match driver {
        "ixgbe" => Some(DpdkPmd::Ixgbe),
        "i40e" => Some(DpdkPmd::I40e),
        "ice" => Some(DpdkPmd::Ice),
        "mlx5_core" => Some(DpdkPmd::Mlx5),
        _ => None,
    }
}

fn binding_mode_for_driver(driver: Option<&str>) -> BindingMode {
    match driver {
        Some("vfio-pci") => BindingMode::VfioPci,
        Some("uio" | "igb_uio") => BindingMode::Uio,
        Some("mlx5_core") => BindingMode::Mlx5Bifurcated,
        Some(_) => BindingMode::KernelNetdev,
        None => BindingMode::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_cpu_list, parse_meminfo_bytes, pcie_generation};

    #[test]
    fn parses_cpu_ranges_and_meminfo() {
        assert_eq!(parse_cpu_list("0-3,6,8-9"), vec![0, 1, 2, 3, 6, 8, 9]);
        assert_eq!(
            parse_meminfo_bytes("MemTotal:       16384 kB\n"),
            Some(16_384 * 1024)
        );
    }

    #[test]
    fn maps_pcie_rates_to_generations() {
        assert_eq!(pcie_generation("16.0 GT/s PCIe"), Some(4));
        assert_eq!(pcie_generation("32.0 GT/s PCIe"), Some(5));
        assert_eq!(pcie_generation("Unknown"), None);
    }
}
