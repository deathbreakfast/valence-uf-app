use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use leptos_use::use_interval_fn;
use orbital::components::{
    AutoGrid, Body1, Caption1, Card, CardContent, CardHeader, ContentContainer, DialogSize,
    EmptyState, StatCard, Subtitle2, ThemeColor, Title3,
};
use orbital::primitives::*;
use uf_product::primitives::Timestamp;

use crate::components::{ActionErrorBar, AdminOnly};
use crate::pages::iter_index::IterRunStatusBadge;
use crate::server::{
    cancel_iter_run, get_iter_run, iter_rows_done, iter_run_is_active, list_iter_run_batches,
    list_iter_run_errors, provide_viewer_admin, short_id, IterBatchView, IterRowErrorView,
};

/// "about 4 minutes", "less than a minute", "about 2 hours".
pub(crate) fn duration_words(seconds: i64) -> String {
    let minutes = (seconds + 30) / 60;
    if seconds < 60 {
        "less than a minute".to_string()
    } else if minutes < 60 {
        format!(
            "about {minutes} minute{}",
            if minutes == 1 { "" } else { "s" }
        )
    } else {
        let hours = (minutes + 30) / 60;
        format!("about {hours} hour{}", if hours == 1 { "" } else { "s" })
    }
}

/// "1,224" for 1224.
pub(crate) fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// "Validation" for `validation`, "Write conflict" for `write_conflict`.
fn words_from_snake(kind: &str) -> String {
    let spaced = kind.replace('_', " ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn rows_sentence(done: i64, total: i64, eta: Option<i64>) -> String {
    let base = format!("{} of {} rows.", thousands(done), thousands(total));
    match eta {
        Some(secs) => {
            let words = duration_words(secs);
            let mut chars = words.chars();
            let words = match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => words,
            };
            format!("{base} {words} left at the current rate.")
        }
        None => base,
    }
}

#[component]
fn RunHeaderSkeleton() -> impl IntoView {
    view! {
        <Skeleton>
            <Flex vertical=true gap=FlexGap::Small>
                <SkeletonItem width="320px" height="28px" />
                <SkeletonItem width="240px" height="16px" />
            </Flex>
        </Skeleton>
    }
}

#[component]
fn TableSkeleton(columns: usize) -> impl IntoView {
    view! {
        <div data-testid="valence-table-skeleton">
            <Skeleton>
                <Flex vertical=true gap=FlexGap::Small>
                    {(0..3)
                        .map(|_| view! {
                            <Flex gap=FlexGap::Medium>
                                {(0..columns).map(|_| view! { <SkeletonItem width="120px" height="16px" /> }).collect_view()}
                            </Flex>
                        })
                        .collect_view()}
                </Flex>
            </Skeleton>
        </div>
    }
}

#[component]
pub fn ValenceIterRunPage() -> impl IntoView {
    provide_viewer_admin();
    let params = use_params_map();
    let schema_name = Memo::new(move |_| {
        params
            .get()
            .get("schema_name")
            .map(|s| s.to_string())
            .unwrap_or_default()
    });
    let run_id_memo = Memo::new(move |_| {
        params
            .get()
            .get("run_id")
            .map(|s| s.to_string())
            .unwrap_or_default()
    });

    let tick = RwSignal::new(0u32);
    let run_res = Resource::new(
        move || (run_id_memo.get(), tick.get()),
        |(rid, _)| async move { get_iter_run(rid).await },
    );

    // Status and rows done, copied out of the resource for the Cancel button and dialog,
    // which live outside the refreshing boundary so a poll never remounts them.
    let status = RwSignal::new(None::<String>);
    let rows_done = RwSignal::new(0i64);
    let iter_label = RwSignal::new(String::new());
    Effect::new(move |_| {
        if let Some(Ok(Some(detail))) = run_res.get() {
            rows_done.set(iter_rows_done(&detail.run));
            iter_label.set(detail.run.iter_name.clone());
            status.set(Some(detail.run.status));
        }
    });
    let active = Signal::derive(move || status.get().is_some_and(|s| iter_run_is_active(&s)));

    use_interval_fn(
        move || {
            if active.get_untracked() {
                tick.update(|n| *n += 1);
            }
        },
        2000,
    );

    let errors_res = Resource::new(
        move || (run_id_memo.get(), tick.get()),
        |(rid, _)| async move { list_iter_run_errors(rid, 0, 50).await },
    );

    let batches_res = Resource::new(
        move || (run_id_memo.get(), tick.get()),
        |(rid, _)| async move { list_iter_run_batches(rid, 0, 50).await },
    );

    let cancel_open = RwSignal::new(false);
    let cancel_action = Action::new(move |rid: &String| {
        let rid = rid.clone();
        async move { cancel_iter_run(rid).await }
    });
    Effect::new(move |_| {
        if let Some(Ok(())) = cancel_action.value().get() {
            tick.update(|n| *n += 1);
        }
    });

    let schema_href = Memo::new(move |_| valence_backend::valence_schema_path(&schema_name.get()));

    view! {
        <ContentContainer data_testid="valence-iter-run-page">
            <Flex vertical=true gap=FlexGap::Large>
                <div id="valence-iter-run-breadcrumb">
                    <Breadcrumb>
                        <BreadcrumbItem>
                            <BreadcrumbButton href="/valence/iters">"Iters"</BreadcrumbButton>
                        </BreadcrumbItem>
                        <BreadcrumbDivider />
                        <BreadcrumbItem>
                            <BreadcrumbButton href=Signal::derive(move || schema_href.get())>
                                {move || schema_name.get()}
                            </BreadcrumbButton>
                        </BreadcrumbItem>
                        <BreadcrumbDivider />
                        <BreadcrumbItem>
                            <BreadcrumbButton current=true>
                                {move || {
                                    let label = iter_label.get();
                                    if label.is_empty() { "Run".to_string() } else { format!("{label} run") }
                                }}
                            </BreadcrumbButton>
                        </BreadcrumbItem>
                    </Breadcrumb>
                </div>

                <div id="valence-iter-run-header">
                    <Transition fallback=move || view! { <RunHeaderSkeleton /> }>
                        {move || match run_res.get() {
                            Some(Ok(Some(detail))) => {
                                let run = detail.run;
                                view! {
                                    <Flex vertical=true gap=FlexGap::Small>
                                        <Flex align=FlexAlign::Center gap=FlexGap::Medium>
                                            <Title3>{format!("{} on {}", run.iter_name, run.target_table)}</Title3>
                                            <IterRunStatusBadge status=run.status.clone() />
                                        </Flex>
                                        <Caption1 color=ThemeColor::NeutralForeground3>
                                            {format!("Run {} · started by {}", short_id(&run.run_id), detail.started_by)}
                                        </Caption1>
                                    </Flex>
                                }
                                .into_any()
                            }
                            Some(Ok(None)) => view! {
                                <MessageBar intent=MessageBarIntent::Warning>"Run not found"</MessageBar>
                            }
                            .into_any(),
                            Some(Err(e)) => view! {
                                <ActionErrorBar error=e verb="open this run" doing="Opening this run" />
                            }
                            .into_any(),
                            None => view! { <RunHeaderSkeleton /> }.into_any(),
                        }}
                    </Transition>
                </div>

                <div id="valence-iter-run-stats">
                    <AutoGrid min="160px">
                        {[
                            ("Rows", 0usize),
                            ("Changed", 1),
                            ("Skipped", 2),
                            ("Failed", 3),
                        ]
                            .into_iter()
                            .map(|(label, idx)| {
                                let value = Signal::derive(move || match run_res.get() {
                                    Some(Ok(Some(d))) => {
                                        let r = d.run;
                                        thousands([r.total_rows, r.processed_rows, r.skipped_rows, r.failed_rows][idx])
                                    }
                                    _ => "—".to_string(),
                                });
                                view! { <StatCard label=label.to_string() value=value /> }
                            })
                            .collect_view()}
                    </AutoGrid>
                </div>

                <Card>
                    <CardHeader>
                        <Subtitle2>"Progress"</Subtitle2>
                    </CardHeader>
                    <CardContent>
                        <Flex vertical=true gap=FlexGap::Medium>
                            <div id="valence-iter-run-progress">
                                <Transition fallback=move || view! { <Skeleton><SkeletonItem width="100%" height="8px" /></Skeleton> }>
                                    {move || run_res.get().and_then(|r| r.ok().flatten()).map(|detail| {
                                        let run = detail.run;
                                        let done = iter_rows_done(&run);
                                        let total = run.total_rows.max(done);
                                        let frac = if total == 0 { 0.0 } else { (done as f64 / total as f64).clamp(0.0, 1.0) };
                                        view! {
                                            <Flex vertical=true gap=FlexGap::Small>
                                                <ProgressBar value=Signal::derive(move || frac) />
                                                <Caption1>{rows_sentence(done, total, detail.eta_seconds)}</Caption1>
                                                {run.error_message.clone().map(|m| view! {
                                                    <MessageBar intent=MessageBarIntent::Warning>{m}</MessageBar>
                                                })}
                                            </Flex>
                                        }
                                    })}
                                </Transition>
                            </div>
                            <div id="valence-iter-run-cancel">
                                <Show when=move || active.get()>
                                    <AdminOnly what="Cancelling a run">
                                        <div data-testid="valence-iter-run-cancel-button">
                                            <Button
                                                appearance=ButtonAppearance::Secondary
                                                disabled=Signal::derive(move || cancel_action.pending().get())
                                                on_click=Callback::new(move |_| cancel_open.set(true))
                                            >
                                                "Cancel run"
                                            </Button>
                                        </div>
                                    </AdminOnly>
                                </Show>
                                {move || cancel_action.value().get().map(|r| match r {
                                    Ok(()) => view! {
                                        <div data-testid="valence-iter-run-cancel-result">
                                            <MessageBar intent=MessageBarIntent::Success>
                                                <MessageBarBody>
                                                    <MessageBarTitle>"Cancel requested"</MessageBarTitle>
                                                    "Workers stop after the batch they hold. Rows already written stay written."
                                                </MessageBarBody>
                                            </MessageBar>
                                        </div>
                                    }
                                    .into_any(),
                                    Err(e) => view! {
                                        <ActionErrorBar error=e verb="cancel runs" doing="Cancelling an iter run" />
                                    }
                                    .into_any(),
                                })}
                            </div>
                        </Flex>
                    </CardContent>
                </Card>

                <div id="valence-iter-run-errors">
                    <Card>
                        <CardHeader>
                            <Subtitle2>"Row errors"</Subtitle2>
                        </CardHeader>
                        <CardContent>
                            <Flex vertical=true gap=FlexGap::Small>
                                <Transition fallback=move || view! { <TableSkeleton columns=4 /> }>
                                    {move || match errors_res.get() {
                                        Some(Ok(page)) => {
                                            let items: Vec<IterRowErrorView> = page.items;
                                            if items.is_empty() {
                                                view! { <EmptyState message="No row errors" /> }.into_any()
                                            } else {
                                                let schema = schema_name.get();
                                                view! {
                                                    <Table>
                                                        <TableHeader>
                                                            <TableRow>
                                                                <TableHeaderCell>"Record"</TableHeaderCell>
                                                                <TableHeaderCell>"Kind"</TableHeaderCell>
                                                                <TableHeaderCell>"What went wrong"</TableHeaderCell>
                                                                <TableHeaderCell>"When"</TableHeaderCell>
                                                            </TableRow>
                                                        </TableHeader>
                                                        <TableBody>
                                                            {items.into_iter().map(|row| {
                                                                let href = valence_backend::valence_entity_path(&schema, &row.row_id);
                                                                view! {
                                                                    <TableRow>
                                                                        <TableCell><A href=href>{row.row_id.clone()}</A></TableCell>
                                                                        <TableCell><Badge appearance=BadgeAppearance::Tint color=BadgeColor::Danger>{words_from_snake(&row.error_kind)}</Badge></TableCell>
                                                                        <TableCell>{row.error_message.clone()}</TableCell>
                                                                        <TableCell><Timestamp value=row.created_at.clone() /></TableCell>
                                                                    </TableRow>
                                                                }
                                                            }).collect_view()}
                                                        </TableBody>
                                                    </Table>
                                                }
                                                .into_any()
                                            }
                                        }
                                        Some(Err(e)) => view! {
                                            <ActionErrorBar error=e verb="read row errors" doing="Reading row errors" />
                                        }
                                        .into_any(),
                                        None => view! { <TableSkeleton columns=4 /> }.into_any(),
                                    }}
                                </Transition>
                                <Caption1 color=ThemeColor::NeutralForeground3>
                                    "Errors name the field and the rule, never the stored value. Workers that quote values have them removed before saving."
                                </Caption1>
                            </Flex>
                        </CardContent>
                    </Card>
                </div>

                <div id="valence-iter-run-batches">
                    <Card>
                        <CardHeader>
                            <Subtitle2>"Batches"</Subtitle2>
                        </CardHeader>
                        <CardContent>
                            <Transition fallback=move || view! { <TableSkeleton columns=6 /> }>
                                {move || match batches_res.get() {
                                    Some(Ok(page)) => {
                                        let items: Vec<IterBatchView> = page.items;
                                        if items.is_empty() {
                                            view! { <EmptyState message="No batches yet" /> }.into_any()
                                        } else {
                                            view! {
                                                <Table>
                                                    <TableHeader>
                                                        <TableRow>
                                                            <TableHeaderCell>"Batch"</TableHeaderCell>
                                                            <TableHeaderCell>"Status"</TableHeaderCell>
                                                            <TableHeaderCell>"Rows"</TableHeaderCell>
                                                            <TableHeaderCell>"Changed"</TableHeaderCell>
                                                            <TableHeaderCell>"Skipped"</TableHeaderCell>
                                                            <TableHeaderCell>"Failed"</TableHeaderCell>
                                                        </TableRow>
                                                    </TableHeader>
                                                    <TableBody>
                                                        {items.into_iter().map(|b| view! {
                                                            <TableRow>
                                                                <TableCell>{b.batch_index + 1}</TableCell>
                                                                <TableCell><IterRunStatusBadge status=b.status.clone() /></TableCell>
                                                                <TableCell>{thousands(b.row_count)}</TableCell>
                                                                <TableCell>{thousands(b.processed)}</TableCell>
                                                                <TableCell>{thousands(b.skipped)}</TableCell>
                                                                <TableCell>{thousands(b.failed)}</TableCell>
                                                            </TableRow>
                                                        }).collect_view()}
                                                    </TableBody>
                                                </Table>
                                            }
                                            .into_any()
                                        }
                                    }
                                    Some(Err(e)) => view! {
                                        <ActionErrorBar error=e verb="read batches" doing="Reading batches" />
                                    }
                                    .into_any(),
                                    None => view! { <TableSkeleton columns=6 /> }.into_any(),
                                }}
                            </Transition>
                        </CardContent>
                    </Card>
                </div>
            </Flex>

            <Dialog open=cancel_open>
                <DialogSurface size=DialogSize::Small>
                    <DialogBody>
                        <DialogTitle>"Cancel this run?"</DialogTitle>
                        <DialogContent>
                            <div data-testid="valence-iter-run-cancel-dialog">
                                <Flex vertical=true gap=FlexGap::Small>
                                    <Body1>
                                        {move || format!(
                                            "Workers finish the batch they hold, then stop. The {} rows already handled keep their new values; nothing is rolled back. You can start the iter again later and it skips rows it already changed.",
                                            thousands(rows_done.get())
                                        )}
                                    </Body1>
                                    <Caption1 color=ThemeColor::NeutralForeground3>"Recorded with your name."</Caption1>
                                </Flex>
                            </div>
                        </DialogContent>
                        <DialogActions>
                            <Button
                                appearance=ButtonAppearance::Secondary
                                on_click=Callback::new(move |_| cancel_open.set(false))
                            >
                                "Keep running"
                            </Button>
                            <Button
                                appearance=ButtonAppearance::Danger
                                on_click=Callback::new(move |_| {
                                    cancel_open.set(false);
                                    cancel_action.dispatch(run_id_memo.get_untracked());
                                })
                            >
                                "Cancel run"
                            </Button>
                        </DialogActions>
                    </DialogBody>
                </DialogSurface>
            </Dialog>
        </ContentContainer>
    }
}

#[cfg(test)]
mod tests {
    use super::{duration_words, rows_sentence, thousands, words_from_snake};

    #[test]
    fn numbers_and_durations_read_as_words() {
        assert_eq!(thousands(1224), "1,224");
        assert_eq!(thousands(2318), "2,318");
        assert_eq!(thousands(12), "12");
        assert_eq!(thousands(1_000_000), "1,000,000");
        assert_eq!(duration_words(20), "less than a minute");
        assert_eq!(duration_words(268), "about 4 minutes");
        assert_eq!(duration_words(60), "about 1 minute");
        assert_eq!(duration_words(7200), "about 2 hours");
    }

    #[test]
    fn rows_sentence_adds_the_time_left_when_known() {
        assert_eq!(
            rows_sentence(1224, 2318, Some(268)),
            "1,224 of 2,318 rows. About 4 minutes left at the current rate."
        );
        assert_eq!(rows_sentence(2318, 2318, None), "2,318 of 2,318 rows.");
    }

    #[test]
    fn kinds_read_as_words() {
        assert_eq!(words_from_snake("write_conflict"), "Write conflict");
        assert_eq!(words_from_snake("validation"), "Validation");
    }
}
