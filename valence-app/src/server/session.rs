//! Who is viewing: the ValenceAdmin check pages use to decide which actions to offer, and
//! the display names run pages show for requesters.
//!
//! The admin check only decides what the page offers. Every mutating server fn keeps its own
//! `permission = "ValenceAdmin"` gate.

use leptos::prelude::*;

/// Whether the signed-in viewer holds ValenceAdmin. Fails closed: no session, no permission
/// backend or a failed check all read as `false`.
#[uf_product_macros::server]
pub async fn viewer_is_valence_admin() -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        if super::helpers::require_authenticated_session()
            .await
            .is_err()
        {
            return Ok(false);
        }
        Ok(
            uf_product::permissions::has_permission(valence_backend::VALENCE_ADMIN_PERMISSION)
                .await,
        )
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!("Server functions require SSR feature")
    }
}

/// The viewer's ValenceAdmin status, read once per page and shared through context.
///
/// `None` until the check returns. It is a client-only resource keyed on nothing, so dialogs,
/// tabs and refreshes on the page never re-run it, and the server render matches the first
/// client render (no admin actions until the check lands).
#[derive(Clone, Copy)]
pub struct ViewerAdmin(LocalResource<Result<bool, ServerFnError>>);

impl ViewerAdmin {
    /// `Some(true)` for ValenceAdmin, `Some(false)` otherwise, `None` while loading.
    pub fn get(&self) -> Option<bool> {
        self.0.get().map(|r| r.unwrap_or(false))
    }
}

/// Start the page's ValenceAdmin check and share it with every component below.
pub fn provide_viewer_admin() -> ViewerAdmin {
    let admin = ViewerAdmin(LocalResource::new(viewer_is_valence_admin));
    provide_context(admin);
    admin
}

/// The page's ValenceAdmin check. A component mounted on a page that didn't provide one
/// starts its own and shares it with its children.
pub fn use_viewer_admin() -> ViewerAdmin {
    use_context::<ViewerAdmin>().unwrap_or_else(provide_viewer_admin)
}

/// Shorten an id to its first six characters plus an ellipsis.
pub fn short_id(id: &str) -> String {
    let mut chars = id.chars();
    let head: String = chars.by_ref().take(6).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

/// A person-facing label for a user record: its display name when readable, else its email,
/// else the id.
#[cfg(feature = "ssr")]
pub(crate) fn user_label(record: Option<&serde_json::Value>, user_id: &str) -> String {
    let field = |name: &str| {
        record
            .and_then(|r| r.get(name))
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    field("display_name")
        .or_else(|| field("name"))
        .or_else(|| field("full_name"))
        .or_else(|| field("email"))
        .unwrap_or_else(|| user_id.to_string())
}

/// Parse an actor stored on a run row: a JSON object, or a string holding one.
#[cfg(feature = "ssr")]
pub(crate) fn parse_stored_actor(raw: &serde_json::Value) -> Option<valence::Actor> {
    match raw {
        serde_json::Value::String(s) => serde_json::from_str(s).ok(),
        serde_json::Value::Null => None,
        other => serde_json::from_value(other.clone()).ok(),
    }
}

/// Load a user under the viewer's Valence, so the user's own read policy decides what shows.
#[cfg(feature = "ssr")]
pub(crate) async fn load_user_label(user_id: &str, viewer: &valence::Valence) -> String {
    use valence::query::QueryCore;

    let user = match QueryCore::get_entity(
        "user",
        user_id,
        viewer,
        valence::use_!(r#"In the **Valence ops console**, on **iter and deletion run** pages, we **load the user who started or asked for the run** so the page can name them instead of showing a raw id. The user's read policy decides whether their name shows; otherwise the id does."#),
    )
    .await
    {
        Ok(Some(entity)) => Some(serde_json::Value::Object(entity.data.into_iter().collect())),
        _ => None,
    };
    user_label(user.as_ref(), user_id)
}

/// The name to show for a stored actor: the user's name, a service name, or "System".
#[cfg(feature = "ssr")]
pub(crate) async fn actor_display_name(
    raw: &serde_json::Value,
    viewer: &valence::Valence,
) -> String {
    match parse_stored_actor(raw) {
        Some(valence::Actor::User { user_id }) => load_user_label(&user_id, viewer).await,
        Some(valence::Actor::ServiceUser { service_name }) => service_name,
        Some(valence::Actor::System { .. }) => "System".to_string(),
        Some(valence::Actor::Anonymous) => "Someone signed out".to_string(),
        None => "Unknown".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::short_id;

    #[test]
    fn short_id_keeps_six_characters_and_marks_the_cut() {
        assert_eq!(short_id("td_01HV9Q2M7K"), "td_01H…");
        assert_eq!(short_id("u_8l2f"), "u_8l2f");
        assert_eq!(short_id(""), "");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn user_label_prefers_name_then_email_then_id() {
        use super::user_label;
        use serde_json::json;

        let named = json!({ "name": "Ada Lovelace", "email": "ada@example.com" });
        assert_eq!(user_label(Some(&named), "u1"), "Ada Lovelace");
        let email_only = json!({ "email": "ada@example.com" });
        assert_eq!(user_label(Some(&email_only), "u1"), "ada@example.com");
        assert_eq!(user_label(None, "u1"), "u1");
        let blank = json!({ "name": "  " });
        assert_eq!(user_label(Some(&blank), "u1"), "u1");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn parse_stored_actor_reads_strings_and_objects() {
        use super::parse_stored_actor;

        let actor = valence::Actor::User {
            user_id: "admin".into(),
        };
        let as_value = serde_json::to_value(&actor).unwrap_or_default();
        let as_string = serde_json::Value::String(as_value.to_string());
        assert_eq!(parse_stored_actor(&as_value), Some(actor.clone()));
        assert_eq!(parse_stored_actor(&as_string), Some(actor));
        assert_eq!(parse_stored_actor(&serde_json::Value::Null), None);
    }
}
