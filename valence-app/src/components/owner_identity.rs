use leptos::prelude::*;
use leptos_router::components::A;
use orbital::components::{Body1, Caption1, EmptyState, IdentityCard, Stack, StackConfig};
use orbital::primitives::*;

use crate::server::{Owner, OwnershipTransferRow};

const META_STACK: StackConfig = StackConfig {
    gap: FlexGap::Size(8),
    horizontal: false,
    align: None,
    justify: None,
};

/// "Active member" for an active ownership row, else the stored status.
fn membership_label(status: &str) -> String {
    match status {
        "active" => "Active member".to_string(),
        "pending_deletion" => "Pending deletion".to_string(),
        "" | "unknown" => "Member".to_string(),
        other => other.replace('_', " "),
    }
}

/// Owner name, handle and readable email for Valence entity pages.
///
/// Shows the name only when the viewer may read the owner's user record;
/// otherwise the card says the owner is hidden.
#[component]
pub fn ValenceOwnerIdentity(owner: Owner) -> impl IntoView {
    let owner_path = owner.owner_entity_path.clone();
    let open_link = owner_path.map(|path| {
        view! {
            <span data-testid="valence-owner-entity-link">
                <A href=path>"Open owner record"</A>
            </span>
        }
    });

    let identity = match (&owner.summary, owner.id.is_empty()) {
        (_, true) => view! {
            <div data-testid="valence-owner-identity-empty">
                <EmptyState message="No owner assigned" />
            </div>
        }
        .into_any(),
        (Some(summary), false) => {
            let subtitle = format!(
                "@{} · {}",
                summary.handle,
                membership_label(&owner.ownership_status)
            );
            view! {
                <div data-testid="valence-owner-identity-card">
                    <IdentityCard
                        name=summary.name.clone()
                        title=summary.name.clone()
                        subtitle=subtitle
                        email=summary.email.clone()
                        avatar_size=40
                        embedded=true
                    />
                </div>
            }
            .into_any()
        }
        (None, false) if owner.owner_kind == "user" => view! {
            <div data-testid="valence-owner-hidden">
                <Body1>"Owner hidden"</Body1>
                <Caption1>"Your read policy doesn't let you read the owner's user record."</Caption1>
            </div>
        }
        .into_any(),
        (None, false) => view! {
            <div data-testid="valence-owner-identity-card">
                <IdentityCard
                    name=owner.id.clone()
                    title=format!("{}: {}", owner.owner_kind, owner.id)
                    subtitle=membership_label(&owner.ownership_status)
                    avatar_size=40
                    embedded=true
                />
            </div>
        }
        .into_any(),
    };

    view! {
        <Stack config=META_STACK>
            {identity}
            <Flex align=FlexAlign::Center gap=FlexGap::Small wrap=FlexWrap::Wrap>
                {owner.is_viewer.then(|| view! {
                    <span data-testid="valence-owner-you">
                        <Badge color=BadgeColor::Brand>"You"</Badge>
                    </span>
                })}
                {open_link}
            </Flex>
        </Stack>
    }
}

/// Transfer history list for ownership changes, newest first as stored.
#[component]
pub fn ValenceOwnerTransferHistory(transfers: Vec<OwnershipTransferRow>) -> impl IntoView {
    if transfers.is_empty() {
        return view! {
            <div data-testid="valence-entity-transfer-history-list">
                <Caption1>"Never transferred."</Caption1>
            </div>
        }
        .into_any();
    }
    let rows = transfers
        .into_iter()
        .map(|t| {
            view! {
                <Stack config=StackConfig::vertical(FlexGap::Size(2))>
                    <Body1>{format!("{} → {}", t.from_owner_id, t.to_owner_id)}</Body1>
                    <Flex gap=FlexGap::Small align=FlexAlign::Center wrap=FlexWrap::Wrap>
                        <Timestamp value=crate::components::stored_time(&t.transferred_at) />
                        <Caption1>{format!("by {}", t.transferred_by)}</Caption1>
                    </Flex>
                    {t.reason.map(|r| view! { <Caption1>{r}</Caption1> })}
                </Stack>
            }
        })
        .collect_view();
    view! {
        <div data-testid="valence-entity-transfer-history-list">
            <Stack config=StackConfig::vertical(FlexGap::Size(12))>{rows}</Stack>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::membership_label;

    #[test]
    fn membership_labels() {
        assert_eq!(membership_label("active"), "Active member");
        assert_eq!(membership_label("pending_deletion"), "Pending deletion");
        assert_eq!(membership_label(""), "Member");
        assert_eq!(membership_label("on_hold"), "on hold");
    }
}
