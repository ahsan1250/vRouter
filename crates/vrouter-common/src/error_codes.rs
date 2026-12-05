//! Error codes registered in `docs/03-interfaces/ERROR_CODE_REGISTRY.md`.
//!
//! The registry is the source of truth. The constants below are checked against it by a unit test.

use std::fmt;

use serde::Serialize;

/// Stable `VR-<DOMAIN>-<NNNN>` error code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct ErrorCode(&'static str);

impl ErrorCode {
    /// Creates a code from its registry string.
    #[must_use]
    pub const fn new(code: &'static str) -> Self {
        Self(code)
    }

    /// Returns the registry string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

pub const VR_SYS_1001: ErrorCode = ErrorCode::new("VR-SYS-1001");
pub const VR_SYS_1002: ErrorCode = ErrorCode::new("VR-SYS-1002");
pub const VR_SYS_1003: ErrorCode = ErrorCode::new("VR-SYS-1003");
pub const VR_SYS_1010: ErrorCode = ErrorCode::new("VR-SYS-1010");
pub const VR_SYS_1020: ErrorCode = ErrorCode::new("VR-SYS-1020");
pub const VR_SYS_1031: ErrorCode = ErrorCode::new("VR-SYS-1031");
pub const VR_SYS_1040: ErrorCode = ErrorCode::new("VR-SYS-1040");
pub const VR_CFG_2001: ErrorCode = ErrorCode::new("VR-CFG-2001");
pub const VR_CFG_2002: ErrorCode = ErrorCode::new("VR-CFG-2002");
pub const VR_CFG_2003: ErrorCode = ErrorCode::new("VR-CFG-2003");
pub const VR_CFG_2004: ErrorCode = ErrorCode::new("VR-CFG-2004");
pub const VR_CFG_2005: ErrorCode = ErrorCode::new("VR-CFG-2005");
pub const VR_CFG_2006: ErrorCode = ErrorCode::new("VR-CFG-2006");
pub const VR_CFG_2007: ErrorCode = ErrorCode::new("VR-CFG-2007");
pub const VR_CFG_2008: ErrorCode = ErrorCode::new("VR-CFG-2008");
pub const VR_SUB_3001: ErrorCode = ErrorCode::new("VR-SUB-3001");
pub const VR_SUB_3002: ErrorCode = ErrorCode::new("VR-SUB-3002");
pub const VR_SUB_3003: ErrorCode = ErrorCode::new("VR-SUB-3003");
pub const VR_SUB_3004: ErrorCode = ErrorCode::new("VR-SUB-3004");
pub const VR_SUB_3005: ErrorCode = ErrorCode::new("VR-SUB-3005");
pub const VR_SUB_3006: ErrorCode = ErrorCode::new("VR-SUB-3006");
pub const VR_SUB_3007: ErrorCode = ErrorCode::new("VR-SUB-3007");
pub const VR_SUB_3008: ErrorCode = ErrorCode::new("VR-SUB-3008");
pub const VR_SUB_3009: ErrorCode = ErrorCode::new("VR-SUB-3009");
pub const VR_SUB_3010: ErrorCode = ErrorCode::new("VR-SUB-3010");
pub const VR_NAT_4001: ErrorCode = ErrorCode::new("VR-NAT-4001");
pub const VR_NAT_4002: ErrorCode = ErrorCode::new("VR-NAT-4002");
pub const VR_NAT_4003: ErrorCode = ErrorCode::new("VR-NAT-4003");
pub const VR_NAT_4004: ErrorCode = ErrorCode::new("VR-NAT-4004");
pub const VR_NAT_4005: ErrorCode = ErrorCode::new("VR-NAT-4005");
pub const VR_NAT_4006: ErrorCode = ErrorCode::new("VR-NAT-4006");
pub const VR_NAT_4007: ErrorCode = ErrorCode::new("VR-NAT-4007");
pub const VR_NAT_4008: ErrorCode = ErrorCode::new("VR-NAT-4008");
pub const VR_RT_5001: ErrorCode = ErrorCode::new("VR-RT-5001");
pub const VR_RT_5002: ErrorCode = ErrorCode::new("VR-RT-5002");
pub const VR_RT_5003: ErrorCode = ErrorCode::new("VR-RT-5003");
pub const VR_RT_5004: ErrorCode = ErrorCode::new("VR-RT-5004");
pub const VR_RT_5005: ErrorCode = ErrorCode::new("VR-RT-5005");
pub const VR_RT_5006: ErrorCode = ErrorCode::new("VR-RT-5006");
pub const VR_RT_5007: ErrorCode = ErrorCode::new("VR-RT-5007");
pub const VR_RT_5008: ErrorCode = ErrorCode::new("VR-RT-5008");
pub const VR_RT_5101: ErrorCode = ErrorCode::new("VR-RT-5101");
pub const VR_RT_5102: ErrorCode = ErrorCode::new("VR-RT-5102");
pub const VR_AAA_6001: ErrorCode = ErrorCode::new("VR-AAA-6001");
pub const VR_AAA_6002: ErrorCode = ErrorCode::new("VR-AAA-6002");
pub const VR_AAA_6003: ErrorCode = ErrorCode::new("VR-AAA-6003");
pub const VR_AAA_6004: ErrorCode = ErrorCode::new("VR-AAA-6004");
pub const VR_AAA_6005: ErrorCode = ErrorCode::new("VR-AAA-6005");
pub const VR_AAA_6006: ErrorCode = ErrorCode::new("VR-AAA-6006");
pub const VR_QOS_7001: ErrorCode = ErrorCode::new("VR-QOS-7001");
pub const VR_QOS_7002: ErrorCode = ErrorCode::new("VR-QOS-7002");
pub const VR_QOS_7003: ErrorCode = ErrorCode::new("VR-QOS-7003");
pub const VR_QOS_7004: ErrorCode = ErrorCode::new("VR-QOS-7004");
pub const VR_SEC_8001: ErrorCode = ErrorCode::new("VR-SEC-8001");
pub const VR_SEC_8002: ErrorCode = ErrorCode::new("VR-SEC-8002");
pub const VR_SEC_8003: ErrorCode = ErrorCode::new("VR-SEC-8003");
pub const VR_AUTH_9001: ErrorCode = ErrorCode::new("VR-AUTH-9001");
pub const VR_AUTH_9002: ErrorCode = ErrorCode::new("VR-AUTH-9002");
pub const VR_AUTH_9003: ErrorCode = ErrorCode::new("VR-AUTH-9003");
pub const VR_AUTH_9004: ErrorCode = ErrorCode::new("VR-AUTH-9004");
pub const VR_AUTH_9005: ErrorCode = ErrorCode::new("VR-AUTH-9005");
pub const VR_DB_1001: ErrorCode = ErrorCode::new("VR-DB-1001");
pub const VR_DB_1002: ErrorCode = ErrorCode::new("VR-DB-1002");
pub const VR_DB_1003: ErrorCode = ErrorCode::new("VR-DB-1003");
pub const VR_HW_1101: ErrorCode = ErrorCode::new("VR-HW-1101");
pub const VR_HW_1102: ErrorCode = ErrorCode::new("VR-HW-1102");
pub const VR_HW_1103: ErrorCode = ErrorCode::new("VR-HW-1103");
pub const VR_HW_1104: ErrorCode = ErrorCode::new("VR-HW-1104");
pub const VR_HW_1105: ErrorCode = ErrorCode::new("VR-HW-1105");
pub const VR_HW_1106: ErrorCode = ErrorCode::new("VR-HW-1106");
pub const VR_HW_1107: ErrorCode = ErrorCode::new("VR-HW-1107");
pub const VR_HW_1108: ErrorCode = ErrorCode::new("VR-HW-1108");
pub const VR_HW_1109: ErrorCode = ErrorCode::new("VR-HW-1109");
pub const VR_HW_1110: ErrorCode = ErrorCode::new("VR-HW-1110");
pub const VR_HW_1111: ErrorCode = ErrorCode::new("VR-HW-1111");
pub const VR_HW_1112: ErrorCode = ErrorCode::new("VR-HW-1112");
pub const VR_HW_1113: ErrorCode = ErrorCode::new("VR-HW-1113");
pub const VR_HW_1114: ErrorCode = ErrorCode::new("VR-HW-1114");
pub const VR_HW_1201: ErrorCode = ErrorCode::new("VR-HW-1201");
pub const VR_HW_1202: ErrorCode = ErrorCode::new("VR-HW-1202");
pub const VR_HW_1203: ErrorCode = ErrorCode::new("VR-HW-1203");
pub const VR_LOG_1201: ErrorCode = ErrorCode::new("VR-LOG-1201");
pub const VR_LOG_1202: ErrorCode = ErrorCode::new("VR-LOG-1202");
pub const VR_DP_1301: ErrorCode = ErrorCode::new("VR-DP-1301");
pub const VR_DP_1302: ErrorCode = ErrorCode::new("VR-DP-1302");
pub const VR_DP_1303: ErrorCode = ErrorCode::new("VR-DP-1303");
pub const VR_DP_1304: ErrorCode = ErrorCode::new("VR-DP-1304");

/// Every code defined by the registry.
pub const ALL: &[ErrorCode] = &[
    VR_SYS_1001,
    VR_SYS_1002,
    VR_SYS_1003,
    VR_SYS_1010,
    VR_SYS_1020,
    VR_SYS_1031,
    VR_SYS_1040,
    VR_CFG_2001,
    VR_CFG_2002,
    VR_CFG_2003,
    VR_CFG_2004,
    VR_CFG_2005,
    VR_CFG_2006,
    VR_CFG_2007,
    VR_CFG_2008,
    VR_SUB_3001,
    VR_SUB_3002,
    VR_SUB_3003,
    VR_SUB_3004,
    VR_SUB_3005,
    VR_SUB_3006,
    VR_SUB_3007,
    VR_SUB_3008,
    VR_SUB_3009,
    VR_SUB_3010,
    VR_NAT_4001,
    VR_NAT_4002,
    VR_NAT_4003,
    VR_NAT_4004,
    VR_NAT_4005,
    VR_NAT_4006,
    VR_NAT_4007,
    VR_NAT_4008,
    VR_RT_5001,
    VR_RT_5002,
    VR_RT_5003,
    VR_RT_5004,
    VR_RT_5005,
    VR_RT_5006,
    VR_RT_5007,
    VR_RT_5008,
    VR_RT_5101,
    VR_RT_5102,
    VR_AAA_6001,
    VR_AAA_6002,
    VR_AAA_6003,
    VR_AAA_6004,
    VR_AAA_6005,
    VR_AAA_6006,
    VR_QOS_7001,
    VR_QOS_7002,
    VR_QOS_7003,
    VR_QOS_7004,
    VR_SEC_8001,
    VR_SEC_8002,
    VR_SEC_8003,
    VR_AUTH_9001,
    VR_AUTH_9002,
    VR_AUTH_9003,
    VR_AUTH_9004,
    VR_AUTH_9005,
    VR_DB_1001,
    VR_DB_1002,
    VR_DB_1003,
    VR_HW_1101,
    VR_HW_1102,
    VR_HW_1103,
    VR_HW_1104,
    VR_HW_1105,
    VR_HW_1106,
    VR_HW_1107,
    VR_HW_1108,
    VR_HW_1109,
    VR_HW_1110,
    VR_HW_1111,
    VR_HW_1112,
    VR_HW_1113,
    VR_HW_1114,
    VR_HW_1201,
    VR_HW_1202,
    VR_HW_1203,
    VR_LOG_1201,
    VR_LOG_1202,
    VR_DP_1301,
    VR_DP_1302,
    VR_DP_1303,
    VR_DP_1304,
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::ALL;

    fn is_error_code(value: &str) -> bool {
        let mut parts = value.split('-');
        matches!(parts.next(), Some("VR"))
            && parts.next().is_some_and(|domain| {
                !domain.is_empty() && domain.chars().all(|c| c.is_ascii_uppercase())
            })
            && parts.next().is_some_and(|number| {
                number.len() == 4 && number.chars().all(|c| c.is_ascii_digit())
            })
            && parts.next().is_none()
    }

    #[test]
    fn constants_match_error_code_registry() {
        let registry = include_str!("../../../docs/03-interfaces/ERROR_CODE_REGISTRY.md");
        let mut documented = BTreeSet::new();
        for line in registry.lines() {
            if let Some(rest) = line.strip_prefix("| ") {
                let code = rest.split('|').next().unwrap_or_default().trim();
                if is_error_code(code) {
                    documented.insert(code.to_owned());
                }
            }
        }

        let constants: BTreeSet<_> = ALL.iter().map(|code| code.as_str().to_owned()).collect();
        assert_eq!(constants.len(), ALL.len(), "duplicate error-code constants");
        assert_eq!(documented, constants, "registry and constants differ");
        assert_eq!(constants.len(), 87, "unexpected registry size");
    }
}
