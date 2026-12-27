//! Spotlight steps for trait detail (`/valence/traits/:trait_name`).

use leptos::prelude::*;
use uf_help_macros::help_spotlight_step;

use super::help_stack;

/// Trait detail page intro.
#[help_spotlight_step(
    route = "/valence/traits/:trait_name",
    feature_highlight = "valence-trait-detail-intro",
    title = "This trait",
    spotlight = "valence-trait-top-bar",
    position = "bottom",
    order = 10
)]
#[component]
pub fn ValenceTraitDetailIntroHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-trait-detail-intro",
        "The crumbs lead back to the Traits list.",
        None,
        &[],
    )
}

/// Overview card.
#[help_spotlight_step(
    route = "/valence/traits/:trait_name",
    feature_highlight = "valence-trait-overview",
    title = "Overview",
    spotlight = "valence-trait-overview",
    position = "top",
    order = 20
)]
#[component]
pub fn ValenceTraitOverviewHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-trait-overview",
        "Overview counts the fields, connections and schemas this trait has.",
        None,
        &[],
    )
}

/// Policies it adds card.
#[help_spotlight_step(
    route = "/valence/traits/:trait_name",
    feature_highlight = "valence-trait-policies",
    title = "Policies it adds",
    spotlight = "valence-trait-policies",
    position = "top",
    order = 22
)]
#[component]
pub fn ValenceTraitPoliciesHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-trait-policies",
        "Every schema with this trait gets these rules. What it allows says who each one lets through.",
        None,
        &[],
    )
}

/// Data uses card.
#[help_spotlight_step(
    route = "/valence/traits/:trait_name",
    feature_highlight = "valence-trait-data-uses",
    title = "Data uses",
    spotlight = "valence-trait-data-uses",
    position = "top",
    order = 25
)]
#[component]
pub fn ValenceTraitDataUsesHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-trait-data-uses",
        "Data uses shows purposes declared on trait QueryAll (and related) helpers. Schema-only calls stay on each schema page instead.",
        None,
        &[],
    )
}

/// Fields table.
#[help_spotlight_step(
    route = "/valence/traits/:trait_name",
    feature_highlight = "valence-trait-fields",
    title = "Fields",
    spotlight = "valence-trait-fields",
    position = "top",
    order = 30
)]
#[component]
pub fn ValenceTraitFieldsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-trait-fields",
        "Each field this trait adds to the schemas that carry it.",
        None,
        &[],
    )
}

/// Connections card.
#[help_spotlight_step(
    route = "/valence/traits/:trait_name",
    feature_highlight = "valence-trait-connections",
    title = "Connections",
    spotlight = "valence-trait-connections",
    position = "top",
    order = 40
)]
#[component]
pub fn ValenceTraitConnectionsHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-trait-connections",
        "Links this trait's fields make to other schemas.",
        None,
        &[],
    )
}

/// Used-by schemas card.
#[help_spotlight_step(
    route = "/valence/traits/:trait_name",
    feature_highlight = "valence-trait-used-by",
    title = "Used by schemas",
    spotlight = "valence-trait-used-by",
    position = "top",
    order = 50
)]
#[component]
pub fn ValenceTraitUsedByHelp() -> impl IntoView {
    help_stack(
        "help-step-valence-trait-used-by",
        "Used by lists every schema that includes this trait. Open a schema row to see how the shared fields appear in context.",
        None,
        &[],
    )
}
