//! Spotlight steps for iter run detail (`/valence/schema/:schema_name/iter/:run_id`).

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

use super::help_stack;

/// Iter run page intro.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/iter/:run_id",
    feature_highlight = "valence-iter-run-intro",
    title = "This iter run",
    spotlight = "valence-iter-run-header",
    position = "bottom",
    order = 10
)]
#[component]
pub fn ValenceIterRunIntroHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-iter-run-intro",
        "One pass of an iter over a schema's rows, with who started it. The trail above leads back to the schema and the iter list.",
        None,
        &[],
    )
}

/// Run counter stats.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/iter/:run_id",
    feature_highlight = "valence-iter-run-stats",
    title = "Run counters",
    spotlight = "valence-iter-run-stats",
    position = "bottom",
    order = 20
)]
#[component]
pub fn ValenceIterRunStatsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-iter-run-stats",
        "Where every row ended up. Changed, Skipped and Failed add up to the rows handled so far.",
        None,
        &[
            "Changed: the iter wrote new values",
            "Skipped: the iter left the row alone",
            "Failed: the row has an entry under Row errors",
        ],
    )
}

/// Progress indicator.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/iter/:run_id",
    feature_highlight = "valence-iter-run-progress",
    title = "Progress",
    spotlight = "valence-iter-run-progress",
    position = "top",
    order = 30
)]
#[component]
pub fn ValenceIterRunProgressHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-iter-run-progress",
        "While the run is active the page refreshes every two seconds, and the time left is worked out from the pace so far.",
        None,
        &[],
    )
}

/// Cancel action.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/iter/:run_id",
    feature_highlight = "valence-iter-run-cancel",
    title = "Cancel run",
    spotlight = "valence-iter-run-cancel",
    position = "top",
    order = 40
)]
#[component]
pub fn ValenceIterRunCancelHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-iter-run-cancel",
        "Cancelling lets workers finish the batch they hold, then stop. Rows already changed keep their values; nothing is rolled back.",
        Some("Only ValenceAdmin can cancel, and only while the run is pending or processing."),
        &[],
    )
}

/// Errors table.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/iter/:run_id",
    feature_highlight = "valence-iter-run-errors",
    title = "Errors",
    spotlight = "valence-iter-run-errors",
    position = "top",
    order = 50
)]
#[component]
pub fn ValenceIterRunErrorsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-iter-run-errors",
        "Each failed row links to its record. Errors name the field and the rule, never the stored value.",
        Some("Fix the cause, then start the iter again; it skips rows it already changed."),
        &[],
    )
}

/// Batches table.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/iter/:run_id",
    feature_highlight = "valence-iter-run-batches",
    title = "Batches",
    spotlight = "valence-iter-run-batches",
    position = "top",
    order = 60
)]
#[component]
pub fn ValenceIterRunBatchesHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-iter-run-batches",
        "Workers take rows in batches. Failures bunched in one batch usually point at a run of bad data rather than the iter.",
        None,
        &[],
    )
}
