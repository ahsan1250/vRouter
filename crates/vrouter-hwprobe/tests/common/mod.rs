#![allow(dead_code)]

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ed25519_compact::{KeyPair, Seed};
use tempfile::TempDir;
use vrouter_hwprobe::{RootedFs, TrustStore};

pub struct FixtureTree {
    dir: TempDir,
}

impl FixtureTree {
    pub fn new() -> Self {
        Self {
            dir: TempDir::new().expect("tempdir"),
        }
    }

    pub fn root(&self) -> &Path {
        self.dir.path()
    }

    pub fn fs(&self) -> RootedFs {
        RootedFs::new(self.root())
    }

    pub fn write(&self, path: &str, content: &str) {
        let physical = self.physical(path);
        if let Some(parent) = physical.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        std::fs::write(physical, content).expect("write fixture");
    }

    pub fn symlink(&self, path: &str, target: &str) {
        let physical = self.physical(path);
        if let Some(parent) = physical.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        symlink(target, physical).expect("symlink fixture");
    }

    pub fn remove(&self, path: &str) {
        let physical = self.physical(path);
        if physical.is_dir() {
            std::fs::remove_dir_all(physical).expect("remove fixture dir");
        } else {
            std::fs::remove_file(physical).expect("remove fixture file");
        }
    }

    fn physical(&self, path: &str) -> PathBuf {
        self.root().join(path.trim_start_matches('/'))
    }

    pub fn standard_host(&self) {
        self.write("/sys/devices/system/cpu/online", "0-3\n");
        for (cpu, core) in [(0, 0), (1, 1), (2, 0), (3, 1)] {
            let base = format!("/sys/devices/system/cpu/cpu{cpu}/topology");
            self.write(&format!("{base}/core_id"), &format!("{core}\n"));
            self.write(&format!("{base}/physical_package_id"), "0\n");
            self.write(&format!("{base}/thread_siblings_list"), &format!("{cpu}\n"));
        }
        self.write("/sys/devices/system/cpu/microcode/version", "0x1\n");
        self.write(
            "/proc/cpuinfo",
            "processor\t: 0\nmodel name\t: Intel(R) Xeon(R) Gold 6338 CPU @ 2.00GHz\ncpu MHz\t\t: 2000.000\nflags\t\t: fpu avx2 avx512f\n\n",
        );
        self.write("/sys/devices/system/node/node0/cpulist", "0-3\n");
        self.write(
            "/sys/devices/system/node/node0/meminfo",
            "Node 0 MemTotal: 16384 kB\n",
        );
        self.write(
            "/sys/devices/system/node/node0/hugepages/hugepages-1048576kB/nr_hugepages",
            "8\n",
        );
        self.write(
            "/sys/devices/system/node/node0/hugepages/hugepages-1048576kB/free_hugepages",
            "4\n",
        );
        self.write(
            "/sys/devices/system/node/node0/hugepages/hugepages-2048kB/nr_hugepages",
            "0\n",
        );
        self.write(
            "/sys/devices/system/node/node0/hugepages/hugepages-2048kB/free_hugepages",
            "0\n",
        );
        self.write(
            "/sys/kernel/mm/hugepages/hugepages-1048576kB/nr_hugepages",
            "8\n",
        );
        self.write(
            "/sys/kernel/mm/hugepages/hugepages-1048576kB/free_hugepages",
            "4\n",
        );
        self.write(
            "/sys/kernel/mm/hugepages/hugepages-2048kB/nr_hugepages",
            "0\n",
        );
        self.write(
            "/sys/kernel/mm/hugepages/hugepages-2048kB/free_hugepages",
            "0\n",
        );
        self.write("/proc/meminfo", "MemTotal:       32768 kB\n");
        self.write("/sys/class/dmi/id/sys_vendor", "TestVendor\n");
        self.write("/sys/class/dmi/id/product_name", "TestRack\n");
        self.write("/sys/class/dmi/id/product_sku", "TEST-SKU\n");
        self.write("/sys/class/dmi/id/bios_version", "1.0.0\n");
        self.write("/sys/class/dmi/id/board_name", "TestBoard\n");
        self.write("/sys/class/dmi/id/chassis_name", "TestChassis\n");

        let pci = "/sys/bus/pci/devices/0000:3b:00.0";
        self.write(&format!("{pci}/vendor"), "0x8086\n");
        self.write(&format!("{pci}/device"), "0x1592\n");
        self.write(&format!("{pci}/subsystem_vendor"), "0x8086\n");
        self.write(&format!("{pci}/subsystem_device"), "0x0002\n");
        self.write(&format!("{pci}/class"), "0x020000\n");
        self.write(&format!("{pci}/numa_node"), "0\n");
        self.write(&format!("{pci}/current_link_speed"), "16.0 GT/s PCIe\n");
        self.write(&format!("{pci}/current_link_width"), "16\n");
        self.write(&format!("{pci}/max_link_speed"), "16.0 GT/s PCIe\n");
        self.write(&format!("{pci}/max_link_width"), "16\n");
        self.write(&format!("{pci}/firmware/version"), "5.10\n");
        self.write(&format!("{pci}/firmware/nvm_version"), "5.10\n");
        self.write(&format!("{pci}/ddp/version"), "1.3.59\n");
        self.symlink(&format!("{pci}/driver"), "../../drivers/ice");
        self.write("/sys/bus/pci/drivers/ice/module/version", "1.0.0\n");

        for (ifname, dev_port, ifindex) in [("eth0", 0, 2), ("eth1", 1, 3)] {
            let base = format!("/sys/class/net/{ifname}");
            self.write(&format!("{base}/ifindex"), &format!("{ifindex}\n"));
            self.write(&format!("{base}/dev_port"), &format!("{dev_port}\n"));
            self.write(&format!("{base}/phys_port_name"), &format!("{dev_port}\n"));
            self.write(&format!("{base}/mtu"), "9000\n");
            self.write(&format!("{base}/operstate"), "up\n");
            self.write(&format!("{base}/speed"), "100000\n");
            self.write(&format!("{base}/duplex"), "full\n");
            self.symlink(
                &format!("{base}/device"),
                "../../../bus/pci/devices/0000:3b:00.0",
            );
        }
    }
}

pub const MATRIX: &str = r#"schema: vrouter.nic-support-matrix/v1
matrix_id: vrouter-nic-test-matrix
version: 0.1.0-test
sequence: 1
not_after: "2099-12-31T23:59:59Z"
signature_key_id: test-key
devices:
  - vendor: Intel
    pci_vendor_id: "8086"
    product_name: Intel Ethernet Network Adapter E810-CQDA2
    product_sku: E810-CQDA2
    port_count: 2
    pmd: ice
    candidate_port_speeds_gbps: [10, 25, 50, 100]
    pcie:
      generation: 4
      lanes: 16
    firmware:
      nvm: "5.10"
      ddp: "1.3.59"
    pci_identity:
      device_id: "1592"
      subsystem_vendor_id: "8086"
      subsystem_device_id: "0002"
      status: exact
    qualification_status: candidate
    allow_dataplane_attach: false
"#;

pub fn test_key() -> KeyPair {
    KeyPair::from_seed(Seed::new([7_u8; 32]))
}

pub fn signed_matrix(matrix: &str) -> (Vec<u8>, String, TrustStore) {
    let key = test_key();
    let bytes = matrix.as_bytes().to_vec();
    let signature = key.sk.sign(bytes.as_slice(), None);
    let mut trust = TrustStore::new();
    trust
        .insert_hex("test-key", &hex::encode(&key.pk[..]))
        .expect("test key");
    (bytes, hex::encode(&signature[..]), trust)
}
