//! Spotlight steps for the iter runs index (`/valence/iters`).

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

use super::help_stack;

/// Iter index page intro.
#[help_spotlight_step(
    route = "/valence/iters",
    feature_highlight = "valence-iters-intro",
    title = "Iter runs",
    spotlight = "valence-iters-page",
    position = "bottom",
    order = 10
)]
#[component]
pub fn ValenceItersIntroHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-iters-intro",
        "Every iter run on this host, newest first, so you can check progress without opening each schema.",
        Some("Admins start iters from a schema's Iters card; everyone signed in can follow them here."),
        &[],
    )
}

/// Iter runs list.
#[help_spotlight_step(
    route = "/valence/iters",
    feature_highlight = "valence-iters-list",
    title = "Recent runs",
    spotlight = "valence-iters-list",
    position = "top",
    order = 20
)]
#[component]
pub fn ValenceItersListHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-iters-list",
        "Status and progress show which runs still need attention. Times are in your timezone; hover one for UTC.",
        None,
        &[
            "Processing: workers are changing rows",
            "Completed: every planned row was handled",
            "Failed or Cancelled: stopped early; open the run for its row errors",
        ],
    )
}

/// Open action on an iter run row.
#[help_spotlight_step(
    route = "/valence/iters",
    feature_highlight = "valence-iters-open",
    title = "Open a run",
    spotlight = "valence-iters-list",
    position = "top",
    order = 30
)]
#[component]
pub fn ValenceItersOpenHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-iters-open",
        "Open a run to see its counters, the time left at the current rate, its row errors and its batches.",
        None,
        &[],
    )
}
