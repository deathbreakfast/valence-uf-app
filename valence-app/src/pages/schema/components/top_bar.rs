use leptos::prelude::*;
use orbital::primitives::*;

/// Breadcrumb for a schema page: Schemas › name.
#[component]
pub fn SchemaTopBar(schema_name: String) -> impl IntoView {
    view! {
        <div id="valence-schema-top-bar" data-testid="valence-schema-top-bar">
            <Breadcrumb>
                <BreadcrumbItem>
                    <BreadcrumbButton href=crate::paths::SCHEMA>"Schemas"</BreadcrumbButton>
                </BreadcrumbItem>
                <BreadcrumbDivider />
                <BreadcrumbItem>
                    <BreadcrumbButton current=true>{schema_name}</BreadcrumbButton>
                </BreadcrumbItem>
            </Breadcrumb>
        </div>
    }
}
