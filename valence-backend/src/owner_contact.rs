//! Owner-card contact resolution under viewer-scoped privacy.

/// Name, handle and email for a record's owner, built only from fields the viewer could read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerContact {
    /// Profile display name, else a name or email on the user record, else the user id.
    pub name: String,
    /// Profile chat handle, else the user id.
    pub handle: String,
    /// Profile contact email, else the user's primary email; `None` when neither is readable.
    pub email: Option<String>,
}

fn text_field(record: Option<&serde_json::Value>, name: &str) -> Option<String> {
    record
        .and_then(|r| r.get(name))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Build the owner card's contact from privacy-filtered `user` and `user_profile` rows.
///
/// Both rows come back from reads under the viewer's own Valence, so a field the viewer
/// can't read is absent and never shows. Returns `None` when neither row was readable:
/// the page then says the owner is hidden instead of echoing the id as a name.
#[must_use]
pub fn owner_contact_from_records(
    user: Option<&serde_json::Value>,
    profile: Option<&serde_json::Value>,
    owner_id: &str,
) -> Option<OwnerContact> {
    if user.is_none() && profile.is_none() {
        return None;
    }
    let email = text_field(profile, "contact_email")
        .or_else(|| text_field(user, "primary_email"))
        .or_else(|| text_field(user, "email"));
    let name = text_field(profile, "display_name")
        .or_else(|| text_field(user, "display_name"))
        .or_else(|| text_field(user, "name"))
        .or_else(|| email.clone())
        .unwrap_or_else(|| owner_id.to_string());
    let handle = text_field(profile, "chat_handle").unwrap_or_else(|| owner_id.to_string());
    Some(OwnerContact {
        name,
        handle,
        email,
    })
}

#[cfg(test)]
mod tests {
    use super::{owner_contact_from_records, OwnerContact};
    use serde_json::json;

    #[test]
    fn profile_display_name_and_handle_win_happy() {
        let user = json!({ "id": "u1", "primary_email": "priya@example.com" });
        let profile = json!({ "display_name": "Priya Raman", "chat_handle": "priya" });
        assert_eq!(
            owner_contact_from_records(Some(&user), Some(&profile), "u1"),
            Some(OwnerContact {
                name: "Priya Raman".into(),
                handle: "priya".into(),
                email: Some("priya@example.com".into()),
            })
        );
    }

    #[test]
    fn visible_email_names_the_owner_without_a_profile() {
        let user = json!({ "email": "a@example.com" });
        let contact = owner_contact_from_records(Some(&user), None, "user1").unwrap();
        assert_eq!(contact.name, "a@example.com");
        assert_eq!(contact.email.as_deref(), Some("a@example.com"));
        assert_eq!(contact.handle, "user1");
    }

    #[test]
    fn missing_email_is_none_sad() {
        let user = json!({ "id": "user1" });
        let contact = owner_contact_from_records(Some(&user), None, "user1").unwrap();
        assert_eq!(contact.name, "user1");
        assert_eq!(contact.email, None);
    }

    #[test]
    fn unreadable_owner_is_hidden_sad() {
        assert_eq!(owner_contact_from_records(None, None, "user1"), None);
    }
}
