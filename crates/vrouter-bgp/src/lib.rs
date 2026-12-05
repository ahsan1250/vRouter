//! bgp crate skeleton.

/// Crate name used by the workspace smoke test.
pub const CRATE_NAME: &str = "vrouter-bgp";

#[cfg(test)]
mod tests {
    #[test]
    fn crate_loads() {
        assert_eq!(super::CRATE_NAME, "vrouter-bgp");
    }
}
