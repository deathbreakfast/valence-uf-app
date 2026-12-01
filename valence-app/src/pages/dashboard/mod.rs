mod charts;
mod my_data_card;
mod my_data_deletions_card;
mod my_storage_card;
mod permission_denied;
mod platform_errors_card;
mod platform_headline_card;
mod platform_reads_card;
mod platform_throughput_card;
mod platform_writes_card;
mod search_header;
mod skeletons;

use leptos::prelude::*;
use orbital::components::{
    AutoGrid, ContentContainer, Flex, FlexGap, FlexWrap, MessageBar, MessageBarIntent, SpacingSize,
    StatCard, Subtitle2,
};

use charts::DashboardPlatformToolbar;
use my_data_card::DashboardMyDataCard;
use my_data_deletions_card::DashboardMyDataDeletionsCard;
use my_storage_card::DashboardMyStorageCard;
use platform_errors_card::DashboardPlatformErrorsCard;
use platform_headline_card::DashboardPlatformHeadlineCard;
use platform_reads_card::DashboardPlatformReadsCard;
use platform_throughput_card::DashboardPlatformThroughputCard;
use platform_writes_card::DashboardPlatformWritesCard;
use search_header::DashboardSearchHeader;

/// Storage card leading Valence Platform, for `ValenceAdmin` holders only: the database
/// size, its monthly cost, the 30-day change and when it was measured.
#[component]
fn DashboardStorageCard() -> impl IntoView {
    use orbital::components::{
        Caption1, Card, CardContent, CardHeader, CardHeaderAction, Link, StatCardVariant, Subtitle1,
    };
    use orbital::primitives::Timestamp;
    use valence_backend::storage::{HistoryState, PriceState, SiteStorage};

    use crate::pages::storage::{
        any_estimated, format_bytes, format_cost, has_sizes, history_change,
    };
    use crate::server::viewer_is_valence_admin;

    // `None` for members: they never call the admin-only read.
    let storage = Resource::new(
        || (),
        |_| async move {
            if viewer_is_valence_admin().await.unwrap_or(false) {
                Some(crate::server::get_site_storage().await)
            } else {
                None
            }
        },
    );

    let card = |site: SiteStorage| {
        let v = &site.view;
        let bytes = v.totals.bytes.filter(|_| has_sizes(&v.size));
        let size = match bytes {
            Some(b) if any_estimated(&v.schemas) => format!("About {}", format_bytes(b)),
            Some(b) => format_bytes(b),
            None => "Not measured".to_string(),
        };
        let cost = match (bytes, v.totals.cost, &v.price) {
            (None, _, _) | (Some(_), None, PriceState::Set { .. }) => "Needs a size".to_string(),
            (Some(_), _, PriceState::Unset) => "Set a price".to_string(),
            (Some(_), Some(c), PriceState::Set { currency, .. }) => format_cost(c, currency),
        };
        let change = match &v.history {
            HistoryState::Points(points) => history_change(points),
            HistoryState::NoneYet | HistoryState::Down => None,
        };
        let change_value = change.map_or_else(
            || "—".to_string(),
            |d| {
                if d > 0 {
                    format!("+{}", format_bytes(d))
                } else {
                    format_bytes(d)
                }
            },
        );
        let change_variant = if change.is_some_and(|d| d > 0) {
            StatCardVariant::Warning
        } else {
            StatCardVariant::Default
        };
        let measured = match site.measured_at {
            Some(at) => view! {
                <Flex gap=FlexGap::Small wrap=FlexWrap::Wrap>
                    <Caption1>"Measured"</Caption1>
                    <Timestamp value=at />
                </Flex>
            }
            .into_any(),
            None => view! { <Caption1>"Not measured yet. Sizes come with the first daily storage run."</Caption1> }.into_any(),
        };
        view! {
            <Flex vertical=true gap=FlexGap::Medium>
                <Flex gap=FlexGap::Medium wrap=FlexWrap::Wrap>
                    <div data-testid="dashboard-storage-size"><StatCard label="Database" value=size /></div>
                    <div data-testid="dashboard-storage-cost"><StatCard label="Cost a month" value=cost /></div>
                    <div data-testid="dashboard-storage-change"><StatCard label="30 days" value=change_value variant=change_variant /></div>
                </Flex>
                {measured}
            </Flex>
        }
        .into_any()
    };

    view! {
        <Transition fallback=|| ()>
            {move || storage.get().flatten().map(|res| view! {
                <div data-testid="dashboard-storage-card">
                    <Card>
                        <CardHeader>
                            <Subtitle1>"Storage"</Subtitle1>
                            <CardHeaderAction slot>
                                <div data-testid="dashboard-storage-open">
                                    <Link href=crate::paths::STORAGE.to_string()>"Open Storage"</Link>
                                </div>
                            </CardHeaderAction>
                        </CardHeader>
                        <CardContent>
                            {match res {
                                Ok(site) => card(site),
                                Err(e) => view! {
                                    <MessageBar intent=MessageBarIntent::Error>{e.to_string()}</MessageBar>
                                }.into_any(),
                            }}
                        </CardContent>
                    </Card>
                </div>
            })}
        </Transition>
    }
}

#[component]
pub fn ValenceDashboardPage() -> impl IntoView {
    let range_secs = RwSignal::new(3600i64);
    let group_by = RwSignal::new("table".to_string());

    view! {
        <ContentContainer max_width="1200px" data_testid="valence-dashboard-page">
            <Flex vertical=true gap=SpacingSize::Size240.flex_gap()>
                <DashboardSearchHeader />

                <AutoGrid min="280px" gap=SpacingSize::Size160>
                    <DashboardMyDataCard />
                    <DashboardMyDataDeletionsCard />
                    <DashboardMyStorageCard />
                </AutoGrid>

                <Subtitle2>"Valence Platform"</Subtitle2>
                <DashboardStorageCard />
                <DashboardPlatformToolbar range_secs=range_secs group_by=group_by />
                <AutoGrid min="400px" gap=SpacingSize::Size160>
                    <DashboardPlatformHeadlineCard range_secs=range_secs.into() />
                    <DashboardPlatformThroughputCard range_secs=range_secs.into() />
                    <DashboardPlatformWritesCard range_secs=range_secs.into() group_by=group_by.into() />
                    <DashboardPlatformReadsCard range_secs=range_secs.into() group_by=group_by.into() />
                    <DashboardPlatformErrorsCard range_secs=range_secs.into() />
                </AutoGrid>
            </Flex>
        </ContentContainer>
    }
}
