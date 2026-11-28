//! Entity id normalization for Valence record lookups.

use crate::validate::ValenceIdError;

/// Normalize `entity_id` from a URL: accepts either a bare record key (e.g. `singleton`)
/// or a full Surreal thing string (e.g. `user:⟨…⟩`) so lookups match record JSON gets.
///
/// Mirrors `valence::connection::extract_id_from_record_display`, falling back to the
/// original string when extraction fails (empty id part).
#[must_use]
pub fn normalize_entity_id_for_lookup(entity_id: String) -> String {
    extract_id_from_record_display(&entity_id).unwrap_or(entity_id)
}

/// Extract the id portion from a `table:id` / bracketed Surreal display string.
///
/// # Errors
///
/// Returns [`ValenceIdError::InvalidRecordIdDisplay`] when the extracted id part is empty.
pub fn extract_id_from_record_display(s: &str) -> Result<String, ValenceIdError> {
    let id = s.split_once(':').map_or(s, |(_, id_part)| id_part).trim();
    let id = id
        .trim_start_matches(['⟨', '‹', '«'])
        .trim_end_matches(['⟩', '›', '»']);
    if id.is_empty() {
        return Err(ValenceIdError::InvalidRecordIdDisplay);
    }
    Ok(id.to_string())
}

/// Creation time in Unix milliseconds encoded in a record id, when the id carries one.
///
/// Reads ULIDs (26 Crockford base32 characters, optionally after a `prefix_`) and
/// UUID v7 ids. Ids without a time, and decoded times before 2000 or after 2200,
/// return `None` so a random id is never shown as a date.
#[must_use]
pub fn created_at_millis_from_id(id: &str) -> Option<i64> {
    const MIN_MS: i64 = 946_684_800_000; // 2000-01-01T00:00:00Z
    const MAX_MS: i64 = 7_258_118_400_000; // 2200-01-01T00:00:00Z
    let id = id.trim();
    let ms = ulid_millis(id.rsplit('_').next().unwrap_or(id)).or_else(|| uuid_v7_millis(id))?;
    (MIN_MS..MAX_MS).contains(&ms).then_some(ms)
}

fn ulid_millis(s: &str) -> Option<i64> {
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    if s.len() != 26 {
        return None;
    }
    let upper = s.to_ascii_uppercase();
    if !upper.bytes().all(|c| ALPHABET.contains(&c)) {
        return None;
    }
    let mut ms: u64 = 0;
    for c in upper[..10].bytes() {
        let digit = ALPHABET.iter().position(|&a| a == c)? as u64;
        ms = (ms << 5) | digit;
    }
    i64::try_from(ms).ok()
}

fn uuid_v7_millis(s: &str) -> Option<i64> {
    let hex: String = s.chars().filter(|c| *c != '-').collect();
    if s.len() != 36 || hex.len() != 32 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    if hex.as_bytes()[12] != b'7' {
        return None;
    }
    i64::from_str_radix(&hex[..12], 16).ok()
}

#[cfg(test)]
mod created_at_tests {
    use super::created_at_millis_from_id;

    #[test]
    fn ulid_time_decoded_happy_path() {
        // 01ARZ3NDEK decodes to 1469922850259 ms (2016-07-30T23:54:10.259Z).
        assert_eq!(
            created_at_millis_from_id("01ARZ3NDEKTSV4RRFFQ69G5FAV"),
            Some(1_469_922_850_259)
        );
    }

    #[test]
    fn prefixed_ulid_decoded() {
        assert_eq!(
            created_at_millis_from_id("td_01ARZ3NDEKTSV4RRFFQ69G5FAV"),
            Some(1_469_922_850_259)
        );
    }

    #[test]
    fn uuid_v7_time_decoded() {
        assert_eq!(
            created_at_millis_from_id("017f22e2-79b0-7cc3-98c4-dc0c0c07398f"),
            Some(0x017f_22e2_79b0)
        );
    }

    #[test]
    fn uuid_v4_has_no_time_sad() {
        assert_eq!(
            created_at_millis_from_id("9b2e6f1c-3d4a-4b5c-8d6e-7f8091a2b3c4"),
            None
        );
    }

    #[test]
    fn plain_ids_have_no_time_sad() {
        assert_eq!(created_at_millis_from_id("admin"), None);
        assert_eq!(created_at_millis_from_id(""), None);
        assert_eq!(created_at_millis_from_id("singleton"), None);
    }

    #[test]
    fn implausible_ulid_time_rejected_sad() {
        assert_eq!(
            created_at_millis_from_id("00000000000000000000000000"),
            None
        );
        assert_eq!(
            created_at_millis_from_id("7ZZZZZZZZZZZZZZZZZZZZZZZZZ"),
            None
        );
    }
}
