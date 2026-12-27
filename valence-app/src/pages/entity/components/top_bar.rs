use leptos::prelude::*;
use orbital::primitives::*;

/// Breadcrumb for a record page: Schemas › schema › record title (or id).
///
/// `current` is `None` while the record loads; its crumb shows a skeleton.
#[component]
pub fn EntityTopBar(schema_name: String, current: Option<String>) -> impl IntoView {
    let schema_href = valence_backend::valence_schema_path(&schema_name);
    view! {
        <div id="valence-entity-top-bar" data-testid="valence-entity-top-bar">
            <Breadcrumb>
                <BreadcrumbItem>
                    <BreadcrumbButton href=crate::paths::SCHEMA>"Schemas"</BreadcrumbButton>
                </BreadcrumbItem>
                <BreadcrumbDivider />
                <BreadcrumbItem>
                    <BreadcrumbButton href=schema_href>{schema_name}</BreadcrumbButton>
                </BreadcrumbItem>
                <BreadcrumbDivider />
                <BreadcrumbItem>
                    {match current {
                        Some(label) => view! {
                            <BreadcrumbButton current=true>{label}</BreadcrumbButton>
                        }
                        .into_any(),
                        None => view! {
                            <Skeleton><SkeletonItem width="120px" height="16px" /></Skeleton>
                        }
                        .into_any(),
                    }}
                </BreadcrumbItem>
            </Breadcrumb>
        </div>
    }
}
