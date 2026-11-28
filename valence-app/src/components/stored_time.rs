//! Turn a stored Valence time into an Orbital `Timestamp` value.

use orbital::primitives::TimestampValue;

/// Integers below this magnitude are legacy Unix seconds (Valence's datetime contract).
const LEGACY_SECONDS_LIMIT: i64 = 100_000_000_000;

/// Valence stores datetimes as Unix milliseconds (older rows as seconds); some rows
/// carry RFC 3339 text. Anything else passes through and `Timestamp` shows it as is.
#[must_use]
pub fn stored_time(raw: &str) -> TimestampValue {
    let raw = raw.trim();
    match raw.parse::<i64>() {
        Ok(n) if n.abs() < LEGACY_SECONDS_LIMIT => TimestampValue::UnixSeconds(n),
        Ok(n) => TimestampValue::UnixMillis(n),
        Err(_) => TimestampValue::from(raw.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::stored_time;
    use orbital::primitives::TimestampValue;

    #[test]
    fn integers_read_as_millis_or_legacy_seconds() {
        assert!(matches!(
            stored_time("1777755482000"),
            TimestampValue::UnixMillis(1_777_755_482_000)
        ));
        assert!(matches!(
            stored_time("1777755482"),
            TimestampValue::UnixSeconds(1_777_755_482)
        ));
    }

    #[test]
    fn text_passes_through() {
        assert!(!matches!(
            stored_time("2026-05-02T20:58:02Z"),
            TimestampValue::UnixMillis(_) | TimestampValue::UnixSeconds(_)
        ));
    }
}
