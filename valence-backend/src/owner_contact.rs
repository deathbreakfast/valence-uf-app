//! Owner-card contact resolution under viewer-scoped privacy.

use serde::{Deserialize, Serialize};

/// The owner of a record as the viewer may see it.
///
/// Built only from records the viewer could read. `email` is `None` when the
/// viewer's read policy hides it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerSummary {
    /// Lepton display name, else the readable email, else the owner id.
    pub name: String,
    /// Handle shown as `@handle`; the owner id when no handle is stored.
    pub handle: String,
    /// Email, only when the viewer may read it.
    pub email: Option<String>,
}

/// Build an [`OwnerSummary`] from privacy-filtered `user` and `user_profile` records.
///
/// Each record holds only the fields the viewer may read. `display_name` comes from
/// the profile, `handle` from either record, and the email from `primary_email` (or
/// `email`) on the user record. A missing value never echoes something hidden: the
/// name falls back to the email and then to `owner_id`.
#[must_use]
pub fn owner_summary_from_records(
    user: Option<&serde_json::Value>,
    profile: Option<&serde_json::Value>,
    owner_id: &str,
) -> OwnerSummary {
    let text = |record: Option<&serde_json::Value>, key: &str| {
        record
            .and_then(|r| r.get(key))
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let email = text(user, "primary_email").or_else(|| text(user, "email"));
    let name = text(profile, "display_name")
        .or_else(|| text(user, "display_name"))
        .or_else(|| email.clone())
        .unwrap_or_else(|| owner_id.to_string());
    let handle = text(profile, "handle")
        .or_else(|| text(user, "handle"))
        .unwrap_or_else(|| owner_id.to_string());
    OwnerSummary {
        name,
        handle,
        email,
    }
}

#[cfg(test)]
mod tests {
    use super::{owner_summary_from_records, OwnerSummary};
    use serde_json::json;

    #[test]
    fn display_name_and_email_used_happy_path() {
        let user = json!({ "primary_email": "priya@example.com" });
        let profile = json!({ "display_name": "Priya Raman" });
        let summary = owner_summary_from_records(Some(&user), Some(&profile), "u_3p5r7n");
        assert_eq!(
            summary,
            OwnerSummary {
                name: "Priya Raman".into(),
                handle: "u_3p5r7n".into(),
                email: Some("priya@example.com".into()),
            }
        );
    }

    #[test]
    fn stored_handle_wins_over_owner_id() {
        let profile = json!({ "display_name": "Priya Raman", "handle": "priya" });
        let summary = owner_summary_from_records(None, Some(&profile), "u_3p5r7n");
        assert_eq!(summary.handle, "priya");
    }

    #[test]
    fn legacy_email_key_still_read() {
        let user = json!({ "email": "a@example.com" });
        let summary = owner_summary_from_records(Some(&user), None, "user1");
        assert_eq!(summary.name, "a@example.com");
        assert_eq!(summary.email.as_deref(), Some("a@example.com"));
    }

    #[test]
    fn hidden_email_is_none_sad() {
        let user = json!({ "id": "user1" });
        let profile = json!({ "display_name": "Ines Okoro" });
        let summary = owner_summary_from_records(Some(&user), Some(&profile), "user1");
        assert_eq!(summary.name, "Ines Okoro");
        assert_eq!(summary.email, None);
    }

    #[test]
    fn absent_records_fall_back_to_owner_id_sad() {
        let summary = owner_summary_from_records(None, None, "user1");
        assert_eq!(summary.name, "user1");
        assert_eq!(summary.handle, "user1");
        assert_eq!(summary.email, None);
    }

    #[test]
    fn blank_values_are_ignored_sad() {
        let user = json!({ "primary_email": "  " });
        let profile = json!({ "display_name": "" });
        let summary = owner_summary_from_records(Some(&user), Some(&profile), "user1");
        assert_eq!(summary.name, "user1");
        assert_eq!(summary.email, None);
    }
}
