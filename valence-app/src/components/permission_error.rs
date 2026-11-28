//! Turn a refused admin action into a sentence with a way to ask for access.

use leptos::prelude::*;
use leptos_router::components::A;
use orbital::primitives::*;
use uf_product::services::permission_server_errors::{
    parse_permission_server_error, PermissionServerError,
};

use super::needs_admin::GAUGE_REQUESTS_PATH;

/// Map a ValenceAdmin denial to a title and a sentence.
///
/// `verb` finishes "You can't …" ("cancel runs"); `doing` names the action as a gerund
/// phrase ("Cancelling an iter run"). Returns `None` for any other error.
pub fn friendly_permission_error(
    error: &ServerFnError,
    verb: &str,
    doing: &str,
) -> Option<(String, String)> {
    match parse_permission_server_error(&error.to_string())? {
        PermissionServerError::Denied { permission }
            if permission.contains(valence_backend::VALENCE_ADMIN_PERMISSION) =>
        {
            Some((
                format!("You can't {verb}"),
                format!(
                    "{doing} needs ValenceAdmin, and your account doesn't have it. A site owner can grant it in Gauge."
                ),
            ))
        }
        _ => None,
    }
}

/// The text of a server error without the transport and category prefixes.
pub fn server_error_sentence(error: &ServerFnError) -> String {
    let text = error.to_string();
    let text = text
        .rsplit_once("error running server function: ")
        .map_or(text.as_str(), |(_, rest)| rest);
    let text = [
        "validation: ",
        "not_found: ",
        "io: ",
        "auth: ",
        "permission: ",
    ]
    .iter()
    .find_map(|prefix| text.strip_prefix(prefix))
    .unwrap_or(text);
    text.to_string()
}

/// An error MessageBar for a failed action. A ValenceAdmin denial reads as a sentence with an
/// "Ask a site owner" button; anything else shows the server's message.
#[component]
pub fn ActionErrorBar(
    /// The error the action returned.
    error: ServerFnError,
    /// Finishes "You can't …".
    verb: &'static str,
    /// The action as a gerund phrase.
    doing: &'static str,
) -> impl IntoView {
    match friendly_permission_error(&error, verb, doing) {
        Some((title, sentence)) => view! {
            <div data-testid="valence-permission-error">
                <MessageBar intent=MessageBarIntent::Error>
                    <MessageBarBody>
                        <MessageBarTitle>{title}</MessageBarTitle>
                        {sentence}
                    </MessageBarBody>
                    <MessageBarActions>
                        <A href=GAUGE_REQUESTS_PATH>
                            <Button appearance=ButtonAppearance::Secondary>"Ask a site owner"</Button>
                        </A>
                    </MessageBarActions>
                </MessageBar>
            </div>
        }
        .into_any(),
        None => view! {
            <div data-testid="valence-action-error">
                <MessageBar intent=MessageBarIntent::Error>
                    <MessageBarBody>{server_error_sentence(&error)}</MessageBarBody>
                </MessageBar>
            </div>
        }
        .into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valence_admin_denial_reads_as_a_sentence() {
        let err = ServerFnError::new("permission_denied::ValenceAdmin");
        let (title, sentence) =
            friendly_permission_error(&err, "cancel runs", "Cancelling an iter run")
                .unwrap_or_default();
        assert_eq!(title, "You can't cancel runs");
        assert_eq!(
            sentence,
            "Cancelling an iter run needs ValenceAdmin, and your account doesn't have it. A site owner can grant it in Gauge."
        );
    }

    #[test]
    fn other_errors_are_not_mapped() {
        let other = ServerFnError::new("io: backend down");
        assert!(friendly_permission_error(&other, "x", "Y").is_none());
        let gauge = ServerFnError::new("permission_denied::GaugeAdmin");
        assert!(friendly_permission_error(&gauge, "x", "Y").is_none());
    }

    #[test]
    fn server_error_sentence_drops_prefixes() {
        let err = ServerFnError::new("validation: A reason is required");
        assert_eq!(server_error_sentence(&err), "A reason is required");
    }
}
