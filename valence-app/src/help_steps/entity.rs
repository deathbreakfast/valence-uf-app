//! Spotlight steps for entity detail (`/valence/schema/:schema_name/id/:entity_id`).

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

use super::help_stack;

/// Entity page intro.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/id/:entity_id",
    feature_highlight = "valence-entity-intro",
    title = "This record",
    spotlight = "valence-entity-top-bar",
    position = "bottom",
    order = 10
)]
#[component]
pub fn ValenceEntityIntroHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-entity-intro",
        "The breadcrumb leads back to the schema. The note under the title names the console's declared use for this page. If you can't read a record, the page says it exists and names the policy that stops you.",
        None,
        &[],
    )
}

/// Field values card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/id/:entity_id",
    feature_highlight = "valence-entity-fields",
    title = "Field values",
    spotlight = "valence-entity-fields",
    position = "top",
    order = 20
)]
#[component]
pub fn ValenceEntityFieldsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-entity-fields",
        "Each field shows its type and value. A hidden field names the read policy that hides it and who can read it.",
        None,
        &[],
    )
}

/// Connections card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/id/:entity_id",
    feature_highlight = "valence-entity-connections",
    title = "Connections",
    spotlight = "valence-entity-connections",
    position = "top",
    order = 30
)]
#[component]
pub fn ValenceEntityConnectionsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-entity-connections",
        "Points to has one link per related record. Rows named schema.field are records elsewhere that point here. The last column says what deleting does.",
        None,
        &[],
    )
}

/// Owner card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/id/:entity_id",
    feature_highlight = "valence-entity-owner",
    title = "Owner",
    spotlight = "valence-entity-owner",
    position = "top",
    order = 40
)]
#[component]
pub fn ValenceEntityOwnerHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-entity-owner",
        "Owner names who this record belongs to when you may read their user record. Expand Transfer history for past owners.",
        Some("The email shows only when your read policy allows it."),
        &[],
    )
}

/// Privacy evaluation card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/id/:entity_id",
    feature_highlight = "valence-entity-privacy",
    title = "Privacy evaluation",
    spotlight = "valence-entity-privacy",
    position = "top",
    order = 50
)]
#[component]
pub fn ValenceEntityPrivacyHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-entity-privacy",
        "Each row shows whether a policy passes for you on this record, action by action.",
        Some("Use it to see why a field or action is closed to you."),
        &[],
    )
}

/// Iter on this record.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/id/:entity_id",
    feature_highlight = "valence-entity-iter-run",
    title = "Iter on this record",
    spotlight = "valence-entity-iter-run",
    position = "top",
    order = 60
)]
#[component]
pub fn ValenceEntityIterRunHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-entity-iter-run",
        "Run an iter on just this record to reprocess it without walking the whole schema.",
        Some("Recent runs for this record show here too."),
        &[],
    )
}

/// Deletion status card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/id/:entity_id",
    feature_highlight = "valence-entity-deletions",
    title = "Deletions",
    spotlight = "valence-entity-deletions",
    position = "top",
    order = 70
)]
#[component]
pub fn ValenceEntityDeletionsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-entity-deletions",
        "Requests to remove this record show here. Admins start one with Delete this record in Quick actions.",
        None,
        &[],
    )
}

/// Export action.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name/id/:entity_id",
    feature_highlight = "valence-entity-export",
    title = "Export",
    spotlight = "valence-entity-export",
    position = "top",
    order = 80
)]
#[component]
pub fn ValenceEntityExportHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-entity-export",
        "Export downloads the fields you can read as JSON.",
        None,
        &[],
    )
}
