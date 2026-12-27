use leptos::prelude::*;
use orbital::components::{
    Body1, Caption1, EmptyState, Link, Persona, PersonaConfig, PersonaSecondaryText, ThemeColor,
};
use orbital::primitives::*;
use uf_product::primitives::Timestamp;

use crate::server::{Owner, OwnershipTransferRow};

fn owner_is_unknown(owner: &Owner) -> bool {
    owner.name == "Unknown" && owner.id == "unknown"
}

/// The ownership status in words: `active` → "Active member".
pub(crate) fn ownership_status_words(owner_kind: &str, status: &str) -> String {
    match (owner_kind, status) {
        ("user", "active") => "Active member".to_string(),
        (_, "active") => "Active".to_string(),
        (_, "pending_deletion") => "Being deleted".to_string(),
        (_, other) => {
            let spaced = other.replace('_', " ");
            let mut chars = spaced.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => spaced,
            }
        }
    }
}

/// "@handle · Active member", or just the status when the handle is hidden.
pub(crate) fn owner_secondary_text(handle: &str, owner_kind: &str, status: &str) -> String {
    let status = ownership_status_words(owner_kind, status);
    if handle.is_empty() || handle == "—" {
        status
    } else {
        format!("@{handle} · {status}")
    }
}

/// Owner Persona for Valence entity pages: name, handle and status, a "You" badge on the
/// viewer's own record, and an email link when the viewer may read it.
#[component]
pub fn ValenceOwnerIdentity(owner: Owner) -> impl IntoView {
    if owner_is_unknown(&owner) {
        return view! {
            <div data-testid="valence-owner-identity-empty">
                <EmptyState message="No owner assigned" />
            </div>
        }
        .into_any();
    }
    let secondary = owner_secondary_text(&owner.handle, &owner.owner_kind, &owner.ownership_status);
    let email = owner.email.clone();
    view! {
        <Flex vertical=true gap=FlexGap::Small>
            <Flex align=FlexAlign::Center gap=FlexGap::Small wrap=FlexWrap::Wrap>
                <div data-testid="valence-owner-identity-card">
                    <Persona config=PersonaConfig::named(owner.name.clone())>
                        <PersonaSecondaryText slot>{secondary}</PersonaSecondaryText>
                    </Persona>
                </div>
                {owner.is_viewer.then(|| view! {
                    <span data-testid="valence-owner-you">
                        <Badge color=BadgeColor::Brand>"You"</Badge>
                    </span>
                })}
            </Flex>
            {email.map(|email| {
                let href = format!("mailto:{email}");
                view! {
                    <span data-testid="valence-owner-email">
                        <Link href=href>{email}</Link>
                    </span>
                }
            })}
        </Flex>
    }
    .into_any()
}

/// Transfer history for ownership changes, newest first, with Timestamps.
#[component]
pub fn ValenceOwnerTransferHistory(transfers: Vec<OwnershipTransferRow>) -> impl IntoView {
    if transfers.is_empty() {
        return view! {
            <div data-testid="valence-entity-transfer-history-list">
                <Caption1 color=ThemeColor::NeutralForeground3>"Never transferred."</Caption1>
            </div>
        }
        .into_any();
    }
    let rows = transfers
        .into_iter()
        .map(|t| {
            let line = format!(
                "From {} {} to {} {}",
                t.from_owner_type, t.from_owner_id, t.to_owner_type, t.to_owner_id
            );
            view! {
                <Flex vertical=true gap=FlexGap::Small>
                    <Body1>{line}</Body1>
                    <Caption1 color=ThemeColor::NeutralForeground3>
                        <Timestamp value=t.transferred_at.clone() />
                        {format!(" by {}", t.transferred_by)}
                    </Caption1>
                    {t.reason.map(|r| view! { <Caption1>{r}</Caption1> })}
                </Flex>
            }
        })
        .collect_view();
    view! {
        <div data-testid="valence-entity-transfer-history-list">
            <Flex vertical=true gap=FlexGap::Medium>{rows}</Flex>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secondary_text_reads_as_handle_and_status() {
        assert_eq!(
            owner_secondary_text("priya", "user", "active"),
            "@priya · Active member"
        );
        assert_eq!(owner_secondary_text("", "user", "active"), "Active member");
        assert_eq!(
            ownership_status_words("user", "pending_deletion"),
            "Being deleted"
        );
        assert_eq!(ownership_status_words("system", "on_hold"), "On hold");
    }
}
