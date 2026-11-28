//! Spotlight steps for deletion run detail (`/valence/schema/:schema_name/deletion/:run_id`).

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

use super::help_stack;

/// Deletion run page intro.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/deletion/:run_id",
    feature_highlight = "valence-deletion-run-intro",
    title = "This deletion run",
    spotlight = "valence-deletion-run-header",
    position = "bottom",
    order = 10
)]
#[component]
pub fn ValenceDeletionRunIntroHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-deletion-run-intro",
        "One request to remove a record and everything that goes with it, from request to done.",
        None,
        &[],
    )
}

/// Progress indicator.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/deletion/:run_id",
    feature_highlight = "valence-deletion-run-progress",
    title = "Progress",
    spotlight = "valence-deletion-run-progress",
    position = "top",
    order = 20
)]
#[component]
pub fn ValenceDeletionRunProgressHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-deletion-run-progress",
        "The stepper shows where the request is; the facts say who asked, why, and the date it must finish by.",
        None,
        &[],
    )
}

/// Cancel action.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/deletion/:run_id",
    feature_highlight = "valence-deletion-run-cancel",
    title = "Cancel or retry",
    spotlight = "valence-deletion-run-cancel",
    position = "top",
    order = 30
)]
#[component]
pub fn ValenceDeletionRunCancelHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-deletion-run-cancel",
        "Cancelling stops before the next step; records already removed stay removed. A failed run can retry just its failed steps.",
        Some("Both need ValenceAdmin. Cancelling asks for a reason, shown on this page."),
        &[],
    )
}

/// Cascade steps table.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/deletion/:run_id",
    feature_highlight = "valence-deletion-run-steps",
    title = "Every step",
    spotlight = "valence-deletion-run-steps",
    position = "top",
    order = 40
)]
#[component]
pub fn ValenceDeletionRunStepsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-deletion-run-steps",
        "Every record the run touches, in the order Valence works through them.",
        Some("Record ids are cut to six characters for people without ValenceAdmin."),
        &[],
    )
}

/// Back link.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/deletion/:run_id",
    feature_highlight = "valence-deletion-run-back",
    title = "Back to the list",
    spotlight = "valence-deletion-run-back",
    position = "top",
    order = 50
)]
#[component]
pub fn ValenceDeletionRunBackHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-deletion-run-back",
        "The trail leads back to the full list of deletions.",
        None,
        &[],
    )
}
