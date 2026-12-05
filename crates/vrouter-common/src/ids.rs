//! Validated identifiers used across control-plane crates.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Monotonic configuration generation.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Generation(u64);

impl Generation {
    /// Initial generation.
    pub const ZERO: Self = Self(0);

    /// Creates a generation from a raw value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Returns the next generation, or `None` on overflow.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }
}

impl fmt::Display for Generation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Invalid identifier.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IdError {
    /// Identifier is empty.
    #[error("identifier is empty")]
    Empty,
    /// Identifier is longer than the allowed maximum.
    #[error("identifier exceeds {max} characters")]
    TooLong {
        /// Maximum allowed length.
        max: usize,
    },
    /// Identifier contains a disallowed character.
    #[error("identifier contains disallowed character {0:?}")]
    InvalidCharacter(char),
    /// PCI BDF does not have the `dddd:bb:ss.f` shape.
    #[error("invalid PCI BDF: {0}")]
    InvalidPciBdf(String),
}

/// Validated logical interface name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct InterfaceId(String);

impl InterfaceId {
    /// Maximum interface-name length.
    pub const MAX_LEN: usize = 64;

    /// Validates and creates an interface identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, IdError> {
        let value = value.into();
        if value.is_empty() {
            return Err(IdError::Empty);
        }
        if value.len() > Self::MAX_LEN {
            return Err(IdError::TooLong { max: Self::MAX_LEN });
        }
        if let Some(ch) = value
            .chars()
            .find(|ch| !(ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':' | '/')))
        {
            return Err(IdError::InvalidCharacter(ch));
        }
        Ok(Self(value))
    }

    /// Returns the interface name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for InterfaceId {
    type Error = IdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl fmt::Display for InterfaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// VRF identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct VrfId(u32);

impl VrfId {
    /// Default VRF identifier.
    pub const DEFAULT: Self = Self(0);

    /// Creates a VRF identifier.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl fmt::Display for VrfId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Subscriber session identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionId(Uuid);

impl SessionId {
    /// Generates a new random session identifier.
    #[must_use]
    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    /// Wraps an existing UUID.
    #[must_use]
    pub const fn from_uuid(value: Uuid) -> Self {
        Self(value)
    }

    /// Returns the underlying UUID.
    #[must_use]
    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// PCI bus/device/function address normalized to lower-case `dddd:bb:ss.f`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct PciBdf(String);

impl PciBdf {
    /// Parses and validates a PCI BDF.
    pub fn parse(value: &str) -> Result<Self, IdError> {
        let invalid = || IdError::InvalidPciBdf(value.to_owned());
        let (domain, rest) = value.split_once(':').ok_or_else(invalid)?;
        let (bus, rest) = rest.split_once(':').ok_or_else(invalid)?;
        let (device, function) = rest.split_once('.').ok_or_else(invalid)?;
        if domain.len() != 4
            || bus.len() != 2
            || device.len() != 2
            || function.len() != 1
            || !domain.chars().all(|ch| ch.is_ascii_hexdigit())
            || !bus.chars().all(|ch| ch.is_ascii_hexdigit())
            || !device.chars().all(|ch| ch.is_ascii_hexdigit())
            || !function.chars().all(|ch| ch.is_ascii_hexdigit())
        {
            return Err(invalid());
        }
        let function = u8::from_str_radix(function, 16).map_err(|_| invalid())?;
        if function > 7 {
            return Err(invalid());
        }
        Ok(Self(format!(
            "{}:{}:{}.{}",
            domain.to_ascii_lowercase(),
            bus.to_ascii_lowercase(),
            device.to_ascii_lowercase(),
            function
        )))
    }

    /// Returns the normalized BDF.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for PciBdf {
    type Err = IdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

impl TryFrom<String> for PciBdf {
    type Error = IdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl fmt::Display for PciBdf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{Generation, InterfaceId, PciBdf};

    #[test]
    fn generation_is_monotonic_and_checked() {
        assert_eq!(Generation::ZERO.next(), Some(Generation::new(1)));
        assert_eq!(Generation::new(u64::MAX).next(), None);
    }

    #[test]
    fn interface_validation_rejects_bad_names() {
        assert!(InterfaceId::new("Ethernet0/0/0").is_ok());
        assert!(InterfaceId::new("").is_err());
        assert!(InterfaceId::new("bad name").is_err());
    }

    #[test]
    fn pci_bdf_is_normalized_and_function_checked() {
        let bdf = PciBdf::parse("0000:3B:00.0").expect("valid BDF");
        assert_eq!(bdf.as_str(), "0000:3b:00.0");
        assert!(PciBdf::parse("0000:3b:00.8").is_err());
        assert!(PciBdf::parse("0:3b:00.0").is_err());
    }
}
