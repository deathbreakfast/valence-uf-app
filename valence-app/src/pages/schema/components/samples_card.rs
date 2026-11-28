use leptos::prelude::*;
use orbital::components::{Caption1, Card, CardContent, EmptyState, Stack, StackConfig};
use orbital::primitives::*;

use crate::components::{ValenceHelpCardHeader, ValenceHelpColumnHeader};
use crate::server::get_schema_samples;

/// Rows shown first, and how many more each "Show 5 more" adds.
const PAGE: u32 = 5;

/// What opening a listed record shows.
pub const NEWEST_RECORDS_CAPTION: &str =
    "Ids only. Opening one shows only what its read policy lets you read.";

/// Newest records of a schema: id and created time, five at a time.
#[component]
pub fn SamplesCard(schema_name: String) -> impl IntoView {
    let shown = RwSignal::new(PAGE);
    let schema_for_resource = schema_name.clone();
    let schema_for_view = StoredValue::new(schema_name);

    // Fetch one extra row to know whether "Show 5 more" has anything to show.
    let samples_res = Resource::new(
        move || (schema_for_resource.clone(), shown.get()),
        |(name, shown)| async move { get_schema_samples(name, shown + 1).await },
    );

    view! {
        <div id="valence-schema-samples" data-testid="valence-schema-samples-card" style="width: 100%;">
            <Card>
                <ValenceHelpCardHeader
                    title="Newest records"
                    description="The latest records in this schema."
                />
                <CardContent>
                    <Stack config=StackConfig::vertical(FlexGap::Size(12))>
                        <span data-testid="valence-samples-caption">
                            <Caption1>{NEWEST_RECORDS_CAPTION}</Caption1>
                        </span>
                        // Transition keeps the rows on screen while "Show 5 more" loads.
                        <Transition fallback=move || view! {
                            <Skeleton>
                                <Stack config=StackConfig::vertical(FlexGap::Size(8))>
                                    <SkeletonItem width="70%" height="16px" />
                                    <SkeletonItem width="60%" height="16px" />
                                    <SkeletonItem width="65%" height="16px" />
                                </Stack>
                            </Skeleton>
                        }>
                            {move || samples_res.get().map(|result| match result {
                                Ok(samples) if samples.is_empty() => view! {
                                    <div data-testid="valence-samples-empty">
                                        <EmptyState message="No records yet" />
                                    </div>
                                }.into_any(),
                                Ok(samples) => {
                                    let limit = shown.get_untracked() as usize;
                                    let has_more = samples.len() > limit;
                                    let schema = schema_for_view.get_value();
                                    let rows = samples
                                        .into_iter()
                                        .take(limit)
                                        .map(|s| {
                                            let href = valence_backend::valence_entity_path(&schema, &s.id);
                                            let created = match s.created_at_ms {
                                                Some(ms) => view! {
                                                    <Timestamp value=TimestampValue::UnixMillis(ms) />
                                                }.into_any(),
                                                None => view! { <Caption1>"—"</Caption1> }.into_any(),
                                            };
                                            view! {
                                                <TableRow attr:data-testid="valence-samples-row">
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
                                                        <TableHeaderCell><ValenceHelpColumnHeader label="Id" /></TableHeaderCell>
                                                        <TableHeaderCell><ValenceHelpColumnHeader label="Created" /></TableHeaderCell>
                                                    </TableRow>
                                                </TableHeader>
                                                <TableBody>{rows}</TableBody>
                                            </Table>
                                        </div>
                                        {has_more.then(|| view! {
                                            <div data-testid="valence-samples-more">
                                                <Button
                                                    appearance=ButtonAppearance::Subtle
                                                    on_click=Callback::new(move |_| shown.update(|n| *n += PAGE))
                                                >
                                                    "Show 5 more"
                                                </Button>
                                            </div>
                                        })}
                                    }.into_any()
                                }
                                Err(err) => view! {
                                    <MessageBar intent=MessageBarIntent::Error>
                                        {format!("Failed to load records: {err}")}
                                    </MessageBar>
                                }.into_any(),
                            })}
                        </Transition>
                    </Stack>
                </CardContent>
            </Card>
        </div>
    }
}
