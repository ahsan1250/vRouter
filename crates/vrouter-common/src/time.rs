//! UTC time helpers.

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// Returns the current UTC time in RFC 3339 form with second precision.
#[must_use]
pub fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .ok()
        .and_then(|value| value.format(&Rfc3339).ok())
        .unwrap_or_default()
}

/// Parses an RFC 3339 timestamp.
pub fn parse_rfc3339(value: &str) -> Result<OffsetDateTime, time::error::Parse> {
    OffsetDateTime::parse(value, &Rfc3339)
}

#[cfg(test)]
mod tests {
    use super::{now_rfc3339, parse_rfc3339};

    #[test]
    fn round_trips_rfc3339() {
        let now = now_rfc3339();
        assert!(parse_rfc3339(&now).is_ok());
    }
}
