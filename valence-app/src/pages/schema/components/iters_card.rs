use leptos::prelude::*;
use leptos_router::components::A;
use orbital::components::{
    Body1, Caption1, Card, CardContent, CardHeader, CardSectionBorder, EmptyState, SectionTitle,
    Stack, StackConfig, ThemeColor,
};
use orbital::primitives::*;
use turf::inline_style_sheet_values;

use crate::components::{ActionErrorBar, NeedsAdmin, ValenceHelpCardHeader};
use crate::pages::iter_index::IterRunRow;
use crate::server::{
    get_schema_iters, host_can_run_iters, list_recent_iter_runs_for_schema, start_iter_run,
    use_viewer_admin, IterInfo, IterRunSummary,
};

/// Where hosts learn to wire Chronon for iters.
const ITER_SETUP_GUIDE: &str =
    "https://github.com/unified-field-dev/valence-platform#getting-started";

const BODY_STACK: StackConfig = StackConfig {
    gap: FlexGap::Size(16),
    horizontal: false,
    align: None,
    justify: None,
};

#[component]
pub fn ItersCard(schema_name: String) -> impl IntoView {
    let schema = StoredValue::new(schema_name);

    let (style_sheet, class_names) = inline_style_sheet_values! {
        .Card { width: 100%; margin: 0; }
        .TableWrap {
            border: 1px solid var(--colorNeutralStroke2);
            border-radius: 8px;
            overflow: hidden;
        }
        .CompactTable { width: 100%; table-layout: fixed; }
        .ActionCol { width: 96px; white-space: nowrap; }
        .Code {
            font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace;
            background-color: var(--colorNeutralBackground3);
            padding: 2px 6px;
            border-radius: 4px;
        }
        .RunsTable { width: 100%; min-width: 520px; }
        .TableScroller { overflow-x: auto; }
    };

    let iters_res = Resource::new(
        move || schema.get_value().clone(),
        |name| async move { get_schema_iters(name).await },
    );

    let admin = use_viewer_admin();
    let is_admin = Signal::derive(move || admin.get() == Some(true));
    let host_res = LocalResource::new(host_can_run_iters);
    // Unknown until the check returns; Start stays disabled until it says yes.
    let host_ready = Signal::derive(move || matches!(host_res.get(), Some(Ok(true))));
    let host_missing = Signal::derive(move || matches!(host_res.get(), Some(Ok(false))));

    let start_action = Action::new(move |(sname, iter): &(String, String)| {
        let sname = sname.clone();
        let iter = iter.clone();
        async move { start_iter_run(sname, iter).await }
    });

    let recent_res = Resource::new(
        move || (schema.get_value().clone(), start_action.version().get()),
        |(name, _)| async move { list_recent_iter_runs_for_schema(name, 5).await },
    );

    view! {
        <style>{style_sheet}</style>
        <div id="valence-schema-iters" data-testid="valence-schema-iters-card" style="width: 100%;">
            <Card class=class_names.card gap=FlexGap::Size(0)>
                                    <ValenceHelpCardHeader
                        title="Iters"
                        description="Background jobs that scan or process records in this table."
                    />
                <CardContent>
                    <Stack config=BODY_STACK>
                        <Caption1 color=ThemeColor::NeutralForeground3>
                            "Registered row-level operations on this schema."
                        </Caption1>

                        <div id="valence-schema-iter-start">
                        <SectionTitle>"Registered iters"</SectionTitle>
                        <Show when=move || is_admin.get() && host_missing.get()>
                            <div data-testid="valence-iter-host-warning">
                                <MessageBar intent=MessageBarIntent::Warning>
                                    <MessageBarBody>
                                        <MessageBarTitle>"Iters can't start on this host"</MessageBarTitle>
                                        "This host doesn't run Chronon, which iters need to schedule their batches. The iters are fine; ask whoever runs the host to add Chronon."
                                    </MessageBarBody>
                                    <MessageBarActions>
                                        <a href=ITER_SETUP_GUIDE target="_blank" rel="noopener">
                                            <Button appearance=ButtonAppearance::Secondary>"Setup guide"</Button>
                                        </a>
                                    </MessageBarActions>
                                </MessageBar>
                            </div>
                        </Show>
                        <Suspense fallback=move || view! { <Skeleton><SkeletonItem width="100%" height="64px" /></Skeleton> }>
                            {move || match iters_res.get() {
                                Some(Ok(iters)) => {
                                    let iters: Vec<IterInfo> = iters;
                                    if iters.is_empty() {
                                        view! {
                                            <EmptyState message="No iters registered" />
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class=class_names.table_wrap>
                                                <Table class=class_names.compact_table>
                                                    <TableHeader>
                                                        <TableRow>
                                                            <TableHeaderCell>"Iter"</TableHeaderCell>
                                                            <Show when=move || is_admin.get()>
                                                                <TableHeaderCell class=class_names.action_col>"Start"</TableHeaderCell>
                                                            </Show>
                                                        </TableRow>
                                                    </TableHeader>
                                                    <TableBody>
                                                        <For
                                                            each=move || iters.clone()
                                                            key=|i| i.name.clone()
                                                            let:iter_info
                                                        >
                                                            {
                                                                let iter_name = StoredValue::new(iter_info.name.clone());
                                                                view! {
                                                                    <TableRow>
                                                                        <TableCell>
                                                                            <code class=class_names.code>
                                                                                {iter_info.name.clone()}
                                                                            </code>
                                                                        </TableCell>
                                                                        <Show when=move || is_admin.get()>
                                                                            <TableCell class=class_names.action_col>
                                                                                <div data-testid="valence-schema-iter-start-button">
                                                                                    <Button
                                                                                        appearance=ButtonAppearance::Primary
                                                                                        disabled=Signal::derive({
                                                                                            let p = start_action.pending();
                                                                                            move || p.get() || !host_ready.get()
                                                                                        })
                                                                                        on_click={
                                                                                            Callback::new(move |_| {
                                                                                                start_action.dispatch((
                                                                                                    schema.get_value().clone(),
                                                                                                    iter_name.get_value(),
                                                                                                ));
                                                                                            })
                                                                                        }
                                                                                    >
                                                                                        "Start"
                                                                                    </Button>
                                                                                </div>
                                                                            </TableCell>
                                                                        </Show>
                                                                    </TableRow>
                                                                }
                                                            }
                                                        </For>
                                                    </TableBody>
                                                </Table>
                                            </div>
                                        }.into_any()
                                    }
                                }
                                Some(Err(e)) => view! {
                                    <MessageBar intent=MessageBarIntent::Error>
                                        {format!("Failed to load iters: {}", e)}
                                    </MessageBar>
                                }.into_any(),
                                None => view! { <Skeleton><SkeletonItem width="100%" height="64px" /></Skeleton> }.into_any(),
                            }}
                        </Suspense>
                        {move || (admin.get() == Some(false)).then(|| view! { <NeedsAdmin what="Starting an iter" /> })}

                        {move || start_action.value().get().map(|r| match r {
                            Err(e) => view! {
                                <ActionErrorBar error=e verb="start iters" doing="Starting an iter" />
                            }.into_any(),
                            Ok(run_id) => {
                                let href = valence_backend::valence_iter_run_path(&schema.get_value(), &run_id);
                                view! {
                                    <MessageBar intent=MessageBarIntent::Success>
                                        <MessageBarBody>"Run started."</MessageBarBody>
                                        <MessageBarActions>
                                            <A href=href><Button appearance=ButtonAppearance::Secondary>"Open run"</Button></A>
                                        </MessageBarActions>
                                    </MessageBar>
                                }.into_any()
                            }
                        })}
                        </div>

                        <CardSectionBorder />

                        <div id="valence-schema-iter-runs">
                        <SectionTitle>"Recent iter runs"</SectionTitle>
                        <Suspense fallback=move || view! { <Skeleton><SkeletonItem width="100%" height="64px" /></Skeleton> }>
                            {move || match recent_res.get() {
                                Some(Ok(runs)) => {
                                    let runs: Vec<IterRunSummary> = runs;
                                    if runs.is_empty() {
                                        view! {
                                            <Caption1 color=ThemeColor::NeutralForeground3>"No runs yet."</Caption1>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class=class_names.table_scroller>
                                                <div class=class_names.table_wrap>
                                                    <Table class=class_names.runs_table>
                                                        <TableHeader>
                                                            <TableRow>
                                                                <TableHeaderCell>"Run"</TableHeaderCell>
                                                                <TableHeaderCell>"Iter"</TableHeaderCell>
                                                                <TableHeaderCell>"Status"</TableHeaderCell>
                                                                <TableHeaderCell>"Progress"</TableHeaderCell>
                                                                <TableHeaderCell>"Started"</TableHeaderCell>
                                                            </TableRow>
                                                        </TableHeader>
                                                        <TableBody>
                                                            <For
                                                                each=move || runs.clone()
                                                                key=|r| r.run_id.clone()
                                                                let:run
                                                            >
                                                                <IterRunRow run=run hide_schema=true />
                                                            </For>
                                                        </TableBody>
                                                    </Table>
                                                </div>
                                            </div>
                                        }.into_any()
                                    }
                                }
                                Some(Err(e)) => view! {
                                    <MessageBar intent=MessageBarIntent::Error>
                                        {crate::components::server_error_sentence(&e)}
                                    </MessageBar>
                                }.into_any(),
                                None => view! { <Skeleton><SkeletonItem width="100%" height="64px" /></Skeleton> }.into_any(),
                            }}
                        </Suspense>
                        </div>
                    </Stack>
                </CardContent>
            </Card>
        </div>
    }
}
