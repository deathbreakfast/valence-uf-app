//! Unscoped data uses page (`/valence/unscoped-uses`).

use leptos::prelude::*;
use orbital::components::{Body1, ContentContainer, Title3};
use orbital::primitives::{Flex, FlexGap, Skeleton, SkeletonItem};

use crate::components::{DataUsesLoadError, DataUsesPanel};
use crate::server::{get_unscoped_data_uses, DataUseRow};

/// Lists QueryCore / raw declared uses that are not schema- or trait-scoped.
#[component]
pub fn ValenceUnscopedUsesPage() -> impl IntoView {
    let uses_res = Resource::new(|| (), |_| async move { get_unscoped_data_uses().await });

    view! {
        <ContentContainer data_testid="valence-unscoped-uses-page">
            <div id="valence-unscoped-uses">
                <Flex vertical=true gap=FlexGap::Large>
                    <Title3>"Unscoped uses"</Title3>
                    <Body1>
                        "Reads and writes that span schemas, so no single schema page lists them. Each one says which schemas it can reach."
                    </Body1>
                    <Suspense fallback=move || view! { <Skeleton><SkeletonItem width="100%" height="160px" /></Skeleton> }>
                        {move || match uses_res.get() {
                            Some(Ok(rows)) => view! {
                                <DataUsesPanel
                                    panel_id="valence-unscoped-data-uses"
                                    title="Unscoped data uses"
                                    description="Why each cross-schema read or write happens, and the schemas it can reach."
                                    rows=rows
                                />
                            }
                            .into_any(),
                            Some(Err(err)) => view! {
                                <DataUsesLoadError error=err what="unscoped uses" />
                            }
                            .into_any(),
                            None => view! { <Skeleton><SkeletonItem width="100%" height="160px" /></Skeleton> }.into_any(),
                        }}
                    </Suspense>
                </Flex>
            </div>
        </ContentContainer>
    }
}
