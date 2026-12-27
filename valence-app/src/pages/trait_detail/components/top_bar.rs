use leptos::prelude::*;
use orbital::primitives::*;

/// Breadcrumb for a trait page: Traits › name.
#[component]
pub fn TraitTopBar(trait_name: String) -> impl IntoView {
    view! {
        <div id="valence-trait-top-bar" data-testid="valence-trait-top-bar">
            <Breadcrumb>
                <BreadcrumbItem>
                    <BreadcrumbButton href=crate::paths::TRAITS>"Traits"</BreadcrumbButton>
                </BreadcrumbItem>
                <BreadcrumbDivider />
                <BreadcrumbItem>
                    <BreadcrumbButton current=true>{trait_name}</BreadcrumbButton>
                </BreadcrumbItem>
            </Breadcrumb>
        </div>
    }
}
