use leptos::prelude::*;

use crate::components::ValenceHelpCardHeader;
use crate::components::{DataUsesLoadError, DataUsesPanel};
use crate::server::{
    get_schema_data_uses, get_schema_personal_fields, DataUseRow, PersonalFieldRow,
};
use orbital::components::{Body1, Caption1, Card, CardContent, Stack, StackConfig, ThemeColor};
use orbital::primitives::{Flex, FlexAlign, FlexGap, Skeleton, SkeletonItem};

const LIST_STACK: StackConfig = StackConfig {
    gap: FlexGap::Size(8),
    horizontal: false,
    align: None,
    justify: None,
};

/// Card listing the schema's `personal: true` fields. Renders nothing when there are none.
#[component]
fn PersonalFieldsCard(fields: Vec<PersonalFieldRow>) -> impl IntoView {
    if fields.is_empty() {
        return ().into_any();
    }
    view! {
        <div id="valence-schema-personal-fields" data-testid="valence-schema-personal-fields" style="width: 100%;">
            <Card>
                <ValenceHelpCardHeader
                    title="Personal fields"
                    description="Fields in this schema that hold personal data about a person."
                />
                <CardContent>
                    <Stack config=LIST_STACK>
                        {fields
                            .into_iter()
                            .map(|f| view! {
                                <Flex gap=FlexGap::Size(8) align=FlexAlign::Center>
                                    <Body1>
                                        <code data-testid="valence-schema-personal-field">{f.name}</code>
                                    </Body1>
                                    <Caption1 color=ThemeColor::NeutralForeground3>{f.field_type}</Caption1>
                                </Flex>
                            })
                            .collect_view()}
                    </Stack>
                </CardContent>
            </Card>
        </div>
    }
    .into_any()
}

/// Schema detail card: declared uses for this table plus trait fan-out.
#[component]
pub fn SchemaDataUsesCard(schema_name: String) -> impl IntoView {
    let schema_for_personal = schema_name.clone();
    let uses_res = Resource::new(
        move || schema_name.clone(),
        |name| async move {
            if name.is_empty() {
                return Ok(Vec::<DataUseRow>::new());
            }
            get_schema_data_uses(name).await
        },
    );

    let personal_res = Resource::new(
        move || schema_for_personal.clone(),
        |name| async move {
            if name.is_empty() {
                return Ok(Vec::<PersonalFieldRow>::new());
            }
            get_schema_personal_fields(name).await
        },
    );

    view! {
        <Suspense fallback=move || view! { <Skeleton><SkeletonItem width="100%" height="160px" /></Skeleton> }>
            {move || match uses_res.get() {
                Some(Ok(rows)) => view! {
                    <DataUsesPanel
                        panel_id="valence-schema-data-uses"
                        title="Data uses"
                        description="Every declared reason rows in this schema are read or changed, the console's own reads included."
                        rows=rows
                        show_referenced=true
                    />
                }
                .into_any(),
                Some(Err(err)) => view! { <DataUsesLoadError error=err what="data uses" /> }
                    .into_any(),
                None => view! { <Skeleton><SkeletonItem width="100%" height="160px" /></Skeleton> }.into_any(),
            }}
        </Suspense>
        <Suspense fallback=|| ()>
            {move || match personal_res.get() {
                Some(Ok(fields)) => view! { <PersonalFieldsCard fields=fields /> }.into_any(),
                Some(Err(err)) => view! { <DataUsesLoadError error=err what="personal fields" /> }
                    .into_any(),
                None => ().into_any(),
            }}
        </Suspense>
    }
}
