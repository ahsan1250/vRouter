//! Read-only host hardware inventory, signed support-matrix matching and fail-closed admission.
//!
//! Phase A covers pre-VPP sysfs/procfs discovery, matrix verification, snapshot publication and
//! forwarding admission. Phase B VPP/DPDK runtime joins are represented only by a trait.

pub mod collectors;
pub mod command;
pub mod discovery;
pub mod fs;
pub mod matrix;
pub mod model;
pub mod netlink;
pub mod runtime;
pub mod snapshot;

pub use collectors::{collect_devlink, collect_ethtool, valid_ifname, CollectorFacts};
pub use command::{
    CommandError, CommandOutput, CommandRunner, SystemCommandRunner, DEFAULT_DEVLINK_PATH,
    DEFAULT_ETHTOOL_PATH,
};
pub use discovery::{HostInventory, NicInventory, Probe, ProbeError};
pub use fs::{FsProvider, RealFs, RootedFs};
pub use matrix::{
    evaluate, load_signed_matrix, load_signed_matrix_at, load_signed_matrix_with_options,
    MatrixDevice, MatrixError, MatrixLoadOptions, SignedMatrix, SupportEvaluation,
    SupportMatrixFile, TrustStore,
};
pub use model::{
    AdmissionDecision, HwcapsSnapshot, NicCapability, NicPortCapability, NicVendor, SupportStatus,
    HWCAPS_SCHEMA_VERSION,
};
pub use netlink::{collect_links, NetlinkError, NetlinkLink};
pub use runtime::{RuntimeCapabilitySource, RuntimeError, RuntimeNicCapability};
pub use snapshot::{
    admission_for, build_snapshot, publish_snapshot, validate_snapshot, SnapshotBuild,
    SnapshotError,
};
