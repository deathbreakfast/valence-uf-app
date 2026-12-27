//! Times for records the page can't read in full: from the ownership row or from the id.

use chrono::{DateTime, TimeZone, Utc};

/// Earliest time an id-derived timestamp is believed (2015-01-01); older values are noise.
const EARLIEST_MS: i64 = 1_420_070_400_000;
/// Values below this are Unix seconds, at or above it milliseconds.
const SECONDS_CUTOFF: i64 = 100_000_000_000;

fn to_rfc3339(dt: DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// RFC 3339 text for a stored instant: RFC 3339 text, Unix seconds or Unix milliseconds,
/// as a JSON string or number. `None` for anything else.
#[must_use]
pub fn rfc3339_from_json(value: &serde_json::Value) -> Option<String> {
    let millis = match value {
        serde_json::Value::String(s) => {
            let s = s.trim();
            if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
                return Some(to_rfc3339(dt.with_timezone(&Utc)));
            }
            s.parse::<i64>().ok()?
        }
        serde_json::Value::Number(n) => n.as_i64()?,
        _ => return None,
    };
    let millis = if millis < SECONDS_CUTOFF {
        millis.checked_mul(1000)?
    } else {
        millis
    };
    Utc.timestamp_millis_opt(millis).single().map(to_rfc3339)
}

fn crockford_value(c: u8) -> Option<i64> {
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let upper = c.to_ascii_uppercase();
    ALPHABET
        .iter()
        .position(|&a| a == upper)
        .and_then(|p| i64::try_from(p).ok())
}

/// Created time encoded in a ULID-style id (`td_01HV9PZX4R…` or a bare ULID): the first ten
/// Crockford base32 characters after the last `_` are milliseconds since the Unix epoch.
///
/// Returns `None` when the id has no such part, or when the decoded time falls before 2015
/// or after `now`, so ids that only look like base32 don't produce a made-up date.
#[must_use]
pub fn created_at_from_id(id: &str, now: DateTime<Utc>) -> Option<String> {
    let tail = id.rsplit('_').next().unwrap_or(id);
    if tail.len() != 10 && tail.len() != 26 {
        return None;
    }
    let mut millis: i64 = 0;
    for &c in &tail.as_bytes()[..10] {
        millis = millis.checked_mul(32)?.checked_add(crockford_value(c)?)?;
    }
    if !(EARLIEST_MS..=now.timestamp_millis()).contains(&millis) {
        return None;
    }
    Utc.timestamp_millis_opt(millis).single().map(to_rfc3339)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 27, 0, 0, 0).unwrap()
    }

    #[test]
    fn json_millis_and_text_parse_happy() {
        assert_eq!(
            rfc3339_from_json(&json!(1_714_298_400_000_i64)).as_deref(),
            Some("2024-04-28T10:00:00Z")
        );
        assert_eq!(
            rfc3339_from_json(&json!("2026-04-28T10:00:00+02:00")).as_deref(),
            Some("2026-04-28T08:00:00Z")
        );
        assert_eq!(
            rfc3339_from_json(&json!("1714298400")).as_deref(),
            Some("2024-04-28T10:00:00Z")
        );
    }

    #[test]
    fn json_other_values_are_none_sad() {
        assert_eq!(rfc3339_from_json(&json!("yesterday")), None);
        assert_eq!(rfc3339_from_json(&json!(null)), None);
        assert_eq!(rfc3339_from_json(&json!({"at": 1})), None);
    }

    #[test]
    fn ulid_prefix_decodes_happy() {
        // 01HV9PZX4R is 2024-04-15 in Crockford base32 milliseconds.
        let at = created_at_from_id("td_01HV9PZX4R", now()).unwrap();
        assert!(at.starts_with("2024-04-"), "{at}");
        let bare = created_at_from_id("01HV9PZX4R6Q3W8N2JD5KXYZ0A", now()).unwrap();
        assert!(bare.starts_with("2024-04-"), "{bare}");
    }

    #[test]
    fn non_ulid_ids_are_none_sad() {
        assert_eq!(created_at_from_id("e2e-my-note-1", now()), None);
        assert_eq!(created_at_from_id("singleton", now()), None);
        // Valid base32 but decodes to a time far in the future.
        assert_eq!(created_at_from_id("ZZZZZZZZZZ", now()), None);
        // Decodes to before 2015.
        assert_eq!(created_at_from_id("0000000001", now()), None);
    }
}
