use leptos::prelude::*;
use orbital::components::{Caption1, Card, CardContent, EmptyState, Link, ThemeColor};
use orbital::primitives::*;
use uf_product::primitives::Timestamp;

use crate::components::ValenceHelpCardHeader;
use crate::server::{get_schema_samples, MAX_SAMPLES};

/// How many ids the card shows first, and how many each Show 5 more adds.
const STEP: u32 = 5;

/// Newest records: ids and created times, to jump to a record.
#[component]
pub fn SamplesCard(schema_name: String) -> impl IntoView {
    let limit = RwSignal::new(STEP);
    let schema = StoredValue::new(schema_name.clone());
    let samples_res = Resource::new(
        move || (schema_name.clone(), limit.get()),
        |(name, limit)| async move { get_schema_samples(name, limit + 1).await },
    );

    view! {
        <div id="valence-schema-samples" data-testid="valence-schema-samples-card">
            <Card>
                <ValenceHelpCardHeader
                    title="Newest records"
                    description="The newest ids in this schema, to jump to a record."
                />
                <CardContent>
                    <Flex vertical=true gap=FlexGap::Medium>
                        <Transition fallback=|| view! {
                            <Skeleton><SkeletonItem width="100%" height="96px" /></Skeleton>
                        }>
                            {move || samples_res.get().map(|r| match r {
                                Ok(samples) if samples.is_empty() => view! {
                                    <div data-testid="valence-samples-empty">
                                        <EmptyState message="No records yet" />
                                    </div>
                                }
                                .into_any(),
                                Ok(mut samples) => {
                                    let shown = limit.get_untracked() as usize;
                                    let more = samples.len() > shown && shown < MAX_SAMPLES as usize;
                                    samples.truncate(shown);
                                    let rows = samples
                                        .into_iter()
                                        .map(|s| {
                                            let href = valence_backend::valence_entity_path(
                                                &schema.get_value(),
                                                &s.id,
                                            );
                                            let created = match s.created_at {
                                                Some(at) => view! { <Timestamp value=at /> }.into_any(),
                                                None => view! {
                                                    <Caption1 color=ThemeColor::NeutralForeground3>"Not recorded"</Caption1>
                                                }
                                                .into_any(),
                                            };
                                            view! {
                                                <TableRow>
                                                    <TableCell><Link href=href>{s.id}</Link></TableCell>
                                                    <TableCell>{created}</TableCell>
                                                </TableRow>
                                            }
                                        })
                                        .collect_view();
                                    view! {
                                        <div data-testid="valence-samples-table">
                                            <Table>
                                                <TableHeader>
                                                    <TableRow>
                                                        <TableHeaderCell>"Id"</TableHeaderCell>
                                                        <TableHeaderCell>"Created"</TableHeaderCell>
                                                    </TableRow>
                                                </TableHeader>
                                                <TableBody>{rows}</TableBody>
                                            </Table>
                                        </div>
                                        {more.then(|| view! {
                                            <div data-testid="valence-samples-more">
                                                <Button
                                                    appearance=ButtonAppearance::Subtle
                                                    on_click=Callback::new(move |_| limit.update(|l| *l += STEP))
                                                >
                                                    "Show 5 more"
                                                </Button>
                                            </div>
                                        })}
                                    }
                                    .into_any()
                                }
                                Err(err) => view! {
                                    <MessageBar intent=MessageBarIntent::Error>
                                        {format!("Failed to load the newest records: {err}")}
                                    </MessageBar>
                                }
                                .into_any(),
                            })}
                        </Transition>
                        <div data-testid="valence-samples-caption">
                            <Caption1 color=ThemeColor::NeutralForeground3>
                                "Ids only. Opening one shows only what its read policy lets you read."
                            </Caption1>
                        </div>
                    </Flex>
                </CardContent>
            </Card>
        </div>
    }
}
