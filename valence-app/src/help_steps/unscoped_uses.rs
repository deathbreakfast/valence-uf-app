//! Spotlight steps for Unscoped uses (`/valence/unscoped-uses`).

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

use super::help_stack;

/// Unscoped uses page intro.
#[help_spotlight_step(
    route = "/valence/unscoped-uses",
    feature_highlight = "valence-unscoped-uses-intro",
    title = "Unscoped uses",
    spotlight = "valence-unscoped-uses",
    position = "bottom",
    order = 10
)]
#[component]
pub fn ValenceUnscopedUsesIntroHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-unscoped-uses-intro",
        "These reads and writes span schemas, so no schema page lists them. Can reach says which schemas each one can touch, and Reaches user data marks those that can touch member records.",
        Some("Valence console rows are this console's own reads. View source opens the declaring line."),
        &[],
    )
}

/// Unscoped data uses card tabs.
#[help_spotlight_step(
    route = "/valence/unscoped-uses",
    feature_highlight = "valence-unscoped-data-uses",
    title = "Op tabs",
    spotlight = "valence-unscoped-data-uses",
    position = "top",
    order = 20
)]
#[component]
pub fn ValenceUnscopedUsesTabsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-unscoped-data-uses",
        "Tabs group declared uses by operation: reads, creates, updates, and deletes. Counts show how many purposes land in each bucket.",
        None,
        &[],
    )
}
