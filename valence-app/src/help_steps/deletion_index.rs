//! Spotlight steps for the deletion runs index (`/valence/deletions`).

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

use super::help_stack;

/// Deletion index page intro.
#[help_spotlight_step(
    route = "/valence/deletions",
    feature_highlight = "valence-deletions-intro",
    title = "Deletion runs",
    spotlight = "valence-deletions-page",
    position = "bottom",
    order = 10
)]
#[component]
pub fn ValenceDeletionsIntroHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-deletions-intro",
        "Every request to remove records: who it's for, who asked and why, and the date it must finish by.",
        Some("A deletion has 30 days to finish. Due by shows that date for each request."),
        &[],
    )
}

/// Deletion runs list.
#[help_spotlight_step(
    route = "/valence/deletions",
    feature_highlight = "valence-deletions-list",
    title = "Recent runs",
    spotlight = "valence-deletions-list",
    position = "top",
    order = 20
)]
#[component]
pub fn ValenceDeletionsListHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-deletions-list",
        "Use the tabs to find runs that need you, and search by person, record or reason.",
        None,
        &[
            "In progress: waiting to start or removing records",
            "Failed: a step couldn't finish; the run page says what to do",
            "Done: every record is gone",
        ],
    )
}

/// Open action on a deletion run row.
#[help_spotlight_step(
    route = "/valence/deletions",
    feature_highlight = "valence-deletions-open",
    title = "Open a run",
    spotlight = "valence-deletions-list",
    position = "top",
    order = 30
)]
#[component]
pub fn ValenceDeletionsOpenHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-deletions-open",
        "Open a request to follow it step by step, see what gets removed, and what Valence doesn't reach.",
        None,
        &[],
    )
}
