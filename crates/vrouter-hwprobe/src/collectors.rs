//! Optional read-only ethtool and devlink collectors.

use crate::command::CommandRunner;

/// Facts returned by optional collectors.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CollectorFacts {
    /// Driver name.
    pub driver: Option<String>,
    /// Driver version.
    pub driver_version: Option<String>,
    /// Firmware version.
    pub firmware_version: Option<String>,
    /// NVM version.
    pub nvm_version: Option<String>,
    /// Non-fatal collector failures.
    pub reasons: Vec<String>,
}

/// Returns whether `ifname` is a safe Linux interface name for an argument array.
#[must_use]
pub fn valid_ifname(ifname: &str) -> bool {
    !ifname.is_empty()
        && ifname.len() <= 15
        && !ifname.starts_with('-')
        && ifname.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'@' | b':' | b'-')
        })
}

/// Collects driver and firmware facts with `ethtool -i`.
#[must_use]
pub fn collect_ethtool(runner: &dyn CommandRunner, ifname: &str) -> CollectorFacts {
    let mut facts = CollectorFacts::default();
    if !valid_ifname(ifname) {
        facts.reasons.push(format!(
            "ethtool skipped: invalid interface name {ifname:?}"
        ));
        return facts;
    }
    match runner.output("ethtool", &["-i", ifname]) {
        Ok(output) if output.success => parse_ethtool(&output.stdout, &mut facts),
        Ok(output) => facts.reasons.push(format!(
            "ethtool -i {ifname} exited nonzero: {}",
            output.stderr.trim()
        )),
        Err(error) => facts
            .reasons
            .push(format!("ethtool -i {ifname} unavailable: {error}")),
    }
    if facts.driver.is_none()
        && facts.driver_version.is_none()
        && facts.firmware_version.is_none()
        && facts.reasons.is_empty()
    {
        facts.reasons.push(format!(
            "ethtool -i {ifname} returned no driver/firmware fields"
        ));
    }
    facts
}

/// Collects firmware and NVM facts with `devlink dev info`.
#[must_use]
pub fn collect_devlink(runner: &dyn CommandRunner, pci_bdf: &str) -> CollectorFacts {
    let mut facts = CollectorFacts::default();
    let target = format!("pci/{pci_bdf}");
    match runner.output("devlink", &["dev", "info", &target]) {
        Ok(output) if output.success => parse_devlink(&output.stdout, &mut facts),
        Ok(output) => facts.reasons.push(format!(
            "devlink dev info {target} exited nonzero: {}",
            output.stderr.trim()
        )),
        Err(error) => facts
            .reasons
            .push(format!("devlink dev info {target} unavailable: {error}")),
    }
    if facts.firmware_version.is_none() && facts.nvm_version.is_none() && facts.reasons.is_empty() {
        facts.reasons.push(format!(
            "devlink dev info {target} returned no fw/nvm fields"
        ));
    }
    facts
}

fn parse_ethtool(stdout: &str, facts: &mut CollectorFacts) {
    for line in stdout.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        match key.trim() {
            "driver" => facts.driver = Some(value.to_owned()),
            "version" => facts.driver_version = Some(value.to_owned()),
            "firmware-version" => facts.firmware_version = Some(value.to_owned()),
            _ => {}
        }
    }
}

fn parse_devlink(stdout: &str, facts: &mut CollectorFacts) {
    for line in stdout.lines() {
        let mut fields = line.split_whitespace();
        let Some(key) = fields.next() else {
            continue;
        };
        let key = key.trim_end_matches(':');
        let value = fields.collect::<Vec<_>>().join(" ");
        if value.is_empty() {
            continue;
        }
        match key {
            "fw.version" => facts.firmware_version = Some(value),
            "fw.nvm" => facts.nvm_version = Some(value),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{collect_devlink, collect_ethtool};
    use crate::command::{CommandError, CommandOutput, CommandRunner};

    struct FakeRunner {
        outputs: BTreeMap<(String, Vec<String>), Result<CommandOutput, CommandError>>,
    }

    impl FakeRunner {
        fn new() -> Self {
            Self {
                outputs: BTreeMap::new(),
            }
        }

        fn insert(&mut self, program: &str, args: &[&str], output: CommandOutput) {
            self.outputs.insert(
                (
                    program.to_owned(),
                    args.iter().map(|arg| (*arg).to_owned()).collect(),
                ),
                Ok(output),
            );
        }

        fn missing(&mut self, program: &str, args: &[&str]) {
            self.outputs.insert(
                (
                    program.to_owned(),
                    args.iter().map(|arg| (*arg).to_owned()).collect(),
                ),
                Err(CommandError::NotFound {
                    program: program.to_owned(),
                }),
            );
        }
    }

    impl CommandRunner for FakeRunner {
        fn output(&self, program: &str, args: &[&str]) -> Result<CommandOutput, CommandError> {
            let key = (
                program.to_owned(),
                args.iter().map(|arg| (*arg).to_owned()).collect(),
            );
            self.outputs.get(&key).cloned().unwrap_or_else(|| {
                Err(CommandError::NotFound {
                    program: program.to_owned(),
                })
            })
        }
    }

    fn output(stdout: &str) -> CommandOutput {
        CommandOutput {
            success: true,
            stdout: stdout.to_owned(),
            stderr: String::new(),
        }
    }

    #[test]
    fn parses_ethtool_driver_and_firmware_fixture() {
        let mut runner = FakeRunner::new();
        runner.insert(
            "ethtool",
            &["-i", "eth0"],
            output("driver: ice\nversion: 1.12.6\nfirmware-version: 4.20 0x8000\nbus-info: 0000:3b:00.0\n"),
        );
        let facts = collect_ethtool(&runner, "eth0");
        assert_eq!(facts.driver.as_deref(), Some("ice"));
        assert_eq!(facts.driver_version.as_deref(), Some("1.12.6"));
        assert_eq!(facts.firmware_version.as_deref(), Some("4.20 0x8000"));
        assert!(facts.reasons.is_empty());
    }

    #[test]
    fn parses_devlink_fw_and_nvm_fixture() {
        let mut runner = FakeRunner::new();
        runner.insert(
            "devlink",
            &["dev", "info", "pci/0000:3b:00.0"],
            output("pci/0000:3b:00.0:\n  versions:\n    running:\n      fw.version 4.20\n      fw.nvm 4.20\n"),
        );
        let facts = collect_devlink(&runner, "0000:3b:00.0");
        assert_eq!(facts.firmware_version.as_deref(), Some("4.20"));
        assert_eq!(facts.nvm_version.as_deref(), Some("4.20"));
        assert!(facts.reasons.is_empty());
    }

    #[test]
    fn invalid_ethtool_ifname_is_skipped_with_reason() {
        let runner = FakeRunner::new();
        for ifname in ["-s", "a b", "", "interface-name-too-long"] {
            let facts = collect_ethtool(&runner, ifname);
            assert!(facts.driver.is_none());
            assert!(
                facts
                    .reasons
                    .iter()
                    .any(|reason| reason.contains("invalid interface name")),
                "{ifname:?}: {:?}",
                facts.reasons
            );
        }
    }

    #[test]
    fn valid_ifname_accepts_kernel_name_characters() {
        for ifname in ["eth0", "enp3s0f0", "eth0.100", "bond0@eth1", "a_b:c-d"] {
            assert!(super::valid_ifname(ifname), "{ifname}");
        }
        assert!(!super::valid_ifname("-eth0"));
        assert!(!super::valid_ifname("a b"));
        assert!(!super::valid_ifname("interface-name-16"));
    }

    #[test]
    fn missing_ethtool_returns_none_and_reason() {
        let mut runner = FakeRunner::new();
        runner.missing("ethtool", &["-i", "eth0"]);
        let facts = collect_ethtool(&runner, "eth0");
        assert!(facts.driver.is_none());
        assert!(facts.firmware_version.is_none());
        assert!(facts
            .reasons
            .iter()
            .any(|reason| reason.contains("ethtool") && reason.contains("not found")));
    }

    #[test]
    fn missing_devlink_returns_none_and_reason() {
        let mut runner = FakeRunner::new();
        runner.missing("devlink", &["dev", "info", "pci/0000:3b:00.0"]);
        let facts = collect_devlink(&runner, "0000:3b:00.0");
        assert!(facts.firmware_version.is_none());
        assert!(facts.nvm_version.is_none());
        assert!(facts
            .reasons
            .iter()
            .any(|reason| reason.contains("devlink") && reason.contains("not found")));
    }
}
