use leptos::prelude::*;
use leptos_router::components::A;
use orbital::components::{
    Body1, Button, ButtonAppearance, Card, CardContent, Flex, FlexAlign, FlexGap, FlexWrap,
};

use crate::components::help::ValenceHelpCardHeader;
use crate::pages::my_data::storage_card::dashboard_sentence;
use crate::server::get_my_storage;

use super::skeletons::DashboardKpiSkeleton;

/// One line about the member's storage, under Your data. Renders nothing when the viewer
/// isn't a user, since `get_my_storage` refuses anyone else.
#[component]
pub fn DashboardMyStorageCard() -> impl IntoView {
    let res = Resource::new(|| (), |_| async move { get_my_storage().await });

    view! {
        <Transition fallback=move || view! { <Card><CardContent><DashboardKpiSkeleton /></CardContent></Card> }>
            {move || res.get().and_then(Result::ok).map(|storage| {
                let sentence = dashboard_sentence(&storage);
                view! {
                    <div data-testid="dashboard-my-storage-card">
                        <Card>
                            <ValenceHelpCardHeader
                                title="Your storage"
                                description="What your records take up in the database."
                            />
                            <CardContent>
                                <Flex gap=FlexGap::Medium wrap=FlexWrap::Wrap align=FlexAlign::Center>
                                    <span data-testid="dashboard-my-storage-summary">
                                        <Body1>{sentence}</Body1>
                                    </span>
                                    <A href=format!("{}#valence-my-data-storage", crate::paths::ME)>
                                        <Button appearance=ButtonAppearance::Secondary>"See it by schema"</Button>
                                    </A>
                                </Flex>
                            </CardContent>
                        </Card>
                    </div>
                }
            })}
        </Transition>
    }
}
