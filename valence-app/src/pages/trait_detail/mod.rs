mod components;

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use orbital::components::{ContentContainer, EmptyState};
use orbital::primitives::*;
use turf::inline_style_sheet_values;

use crate::pages::trait_detail::components::*;
use crate::server::get_trait;

#[component]
pub fn ValenceTraitDetailPage() -> impl IntoView {
    let params = use_params_map();
    let trait_name = Memo::new(move |_| {
        params
            .get()
            .get("trait_name")
            .map(|s| s.to_string())
            .unwrap_or_default()
    });

    let trait_res = Resource::new(
        move || trait_name.get(),
        |name| async move {
            if name.is_empty() {
                return Ok(None);
            }
            get_trait(name).await
        },
    );

    let (style_sheet, class_names) = inline_style_sheet_values! {
        .GridTwo {
            align-items: start;
        }

        .Section {
            display: flex;
            flex-direction: column;
            gap: 24px;
        }
    };

    view! {
        <style>{style_sheet}</style>
        <ContentContainer data_testid="valence-trait-detail-page">
            <Suspense fallback=move || view! {
                <Flex vertical=true gap=FlexGap::Large>
                    <TraitTopBar trait_name=trait_name.get_untracked() />
                    <Skeleton><SkeletonItem width="100%" height="240px" /></Skeleton>
                </Flex>
            }>
                {move || match trait_res.get() {
                    Some(Ok(Some(detail))) => {
                        let detail = detail.clone();
                        let field_count = detail.fields.len();
                        let conn_count = detail.connections.len();
                        let impl_count = detail.implementors.len();
                        view! {
                            <Flex vertical=true gap=FlexGap::Large>
                            <TraitTopBar trait_name=detail.name.clone() />

                            <Grid config=GridConfig::with_gaps(2, 24, 0) class=class_names.grid_two>
                                // Left column
                                <GridItem><div class=class_names.section>
                                    <TraitOverviewCard
                                        trait_name=detail.name.clone()
                                        field_count=field_count
                                        connection_count=conn_count
                                        implementor_count=impl_count
                                    />
                                    <TraitPoliciesCard policies=detail.policies.clone() />
                                    <TraitDataUsesCard trait_name=detail.name.clone() />
                                    <TraitFieldsTable
                                        trait_name=detail.name.clone()
                                        fields=detail.fields.clone()
                                    />
                                    <TraitConnectionsCard
                                        trait_name=detail.name.clone()
                                        connections=detail.connections.clone()
                                    />
                                </div></GridItem>

                                // Right column
                                <GridItem><div class=class_names.section>
                                    <UsedByCard implementors=detail.implementors.clone() />
                                </div></GridItem>
                            </Grid>
                            </Flex>
                        }.into_any()
                    }
                    Some(Ok(None)) => view! {
                        <div data-testid="valence-trait-missing">
                            <EmptyState
                                message="No trait with this name"
                                description="Check the name, or pick one from the Traits list."
                                icon=icondata::AiSearchOutlined
                            />
                        </div>
                    }.into_any(),
                    Some(Err(err)) => view! {
                        <MessageBar intent=MessageBarIntent::Error>
                            {format!("Failed to load trait: {}", err.to_string())}
                        </MessageBar>
                    }.into_any(),
                    None => view! { <Skeleton><SkeletonItem width="100%" height="240px" /></Skeleton> }.into_any(),
                }}
            </Suspense>
        </ContentContainer>
    }
}
