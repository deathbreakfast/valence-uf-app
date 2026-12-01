use leptos::prelude::*;
use orbital::primitives::*;

use crate::server::deletion_status_label;

/// Colour for a deletion run status: waiting and cancelled subtle, removing informative, done
/// success, failed danger.
pub fn deletion_status_color(status: &str) -> BadgeColor {
    match status {
        "processing" | "running" => BadgeColor::Informative,
        "completed" => BadgeColor::Success,
        "failed" => BadgeColor::Danger,
        _ => BadgeColor::Subtle,
    }
}

/// Badge for a Valence deletion run status, in words.
#[component]
pub fn DeletionRunStatusBadge(#[prop(into)] status: String) -> impl IntoView {
    let color = deletion_status_color(&status);
    view! {
        <Badge appearance=BadgeAppearance::Tint color=color>{deletion_status_label(&status)}</Badge>
    }
}
