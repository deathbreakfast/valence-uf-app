//! Spotlight steps for schema detail (`/valence/schema/:schema_name`).

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

use super::help_stack;

/// Schema detail page intro.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-detail-intro",
    title = "This schema",
    spotlight = "valence-schema-top-bar",
    position = "bottom",
    order = 10
)]
#[component]
pub fn ValenceSchemaDetailIntroHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-detail-intro",
        "Everyone signed in can open this page. Record ids show; stored values show only on records your read policy allows.",
        None,
        &[],
    )
}

/// Overview card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-overview",
    title = "Overview",
    spotlight = "valence-schema-overview",
    position = "bottom",
    order = 20
)]
#[component]
pub fn ValenceSchemaOverviewHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-overview",
        "Overview gives this schema's description, record count and retention.",
        None,
        &[],
    )
}

/// Data uses card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-data-uses",
    title = "Data uses",
    spotlight = "valence-schema-data-uses",
    position = "top",
    order = 25
)]
#[component]
pub fn ValenceSchemaDataUsesHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-data-uses",
        "Every declared reason this schema's rows are read or changed, the console's own reads included (tagged Valence console). View source opens the line that declares it.",
        Some("Referenced rows name the schema the read started from. Rows tagged via a trait come from that trait's helpers."),
        &[],
    )
}

/// Sample records card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-samples",
    title = "Sample records",
    spotlight = "valence-schema-samples",
    position = "top",
    order = 30
)]
#[component]
pub fn ValenceSchemaSamplesHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-samples",
        "Newest records lists the latest ids and when each was created.",
        Some("Opening one shows only what its read policy lets you read."),
        &[],
    )
}

/// Open latest record action.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-open-latest",
    title = "Open latest record",
    spotlight = "valence-schema-open-latest",
    position = "top",
    order = 40
)]
#[component]
pub fn ValenceSchemaOpenLatestHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-open-latest",
        "Open latest jumps straight to the most recently touched record in this schema — handy when you know data exists but not which id.",
        None,
        &[],
    )
}

/// Export action.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-export",
    title = "Export",
    spotlight = "valence-schema-export",
    position = "top",
    order = 50
)]
#[component]
pub fn ValenceSchemaExportHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-export",
        "Export downloads schema metadata and sample rows for offline review or sharing with your team.",
        None,
        &[],
    )
}

/// Privacy policies card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-privacy",
    title = "Privacy policies",
    spotlight = "valence-schema-privacy",
    position = "top",
    order = 60
)]
#[component]
pub fn ValenceSchemaPrivacyHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-privacy",
        "Privacy policies describe who may read or write each field on records in this schema.",
        Some("Open a record later to see how policies evaluate for a specific row and actor."),
        &[],
    )
}

/// Fields table.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-fields",
    title = "Fields",
    spotlight = "valence-schema-fields",
    position = "top",
    order = 70
)]
#[component]
pub fn ValenceSchemaFieldsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-fields",
        "Flags mark the primary key and Indexed, Unique and Optional fields. \"from <trait>\" means a trait added the field.",
        None,
        &[
            "Primary key: the id column for each record",
            "Foreign key: a pointer to a row in another schema",
        ],
    )
}

/// Connections card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-connections",
    title = "Connections",
    spotlight = "valence-schema-connections",
    position = "top",
    order = 80
)]
#[component]
pub fn ValenceSchemaConnectionsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-connections",
        "Connections map how this schema links to others — incoming and outgoing foreign keys drawn as a graph.",
        Some("Use it to understand cascade deletes and join paths."),
        &[],
    )
}

/// Traits card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-traits",
    title = "Traits",
    spotlight = "valence-schema-traits",
    position = "top",
    order = 90
)]
#[component]
pub fn ValenceSchemaTraitsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-traits",
        "Traits add shared fields and policies to this schema.",
        Some("Open one to see the policies it adds."),
        &[],
    )
}

/// Start iter action.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-iter-start",
    title = "Start an iter",
    spotlight = "valence-schema-iter-start",
    position = "top",
    order = 100
)]
#[component]
pub fn ValenceSchemaIterStartHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-iter-start",
        "An iter walks many records in batch — like a librarian checking every book on a shelf. Start one here when you need to reprocess or migrate rows.",
        None,
        &[],
    )
}

/// Iter run history.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-iter-runs",
    title = "Iter run history",
    spotlight = "valence-schema-iter-runs",
    position = "top",
    order = 110
)]
#[component]
pub fn ValenceSchemaIterRunsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-iter-runs",
        "Past and in-flight iter runs for this schema appear here. Open a run to see progress, errors, and batches.",
        None,
        &[],
    )
}

/// Deletion runs card.
#[help_spotlight_step(
    route = "/valence/schema/:schema_name",
    feature_highlight = "valence-schema-deletions",
    title = "Deletion runs",
    spotlight = "valence-schema-deletions",
    position = "top",
    order = 120
)]
#[component]
pub fn ValenceSchemaDeletionsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-schema-deletions",
        "Deletion runs track cascade removes for records in this schema. Each run lists steps as dependent rows are cleaned up.",
        Some("Open a run to watch progress or cancel work that is still going."),
        &[],
    )
}
