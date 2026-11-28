mod cancel_dialog;
mod outside_card;
mod summary_card;

pub(crate) use summary_card::DeletionSummaryTable;

use std::collections::HashSet;

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use leptos_use::use_interval_fn;
use orbital::components::{
    AutoGrid, Body1, Caption1, Card, CardContent, CardHeader, ContentContainer, Persona,
    PersonaConfig, Step, StepStatus, Stepper, Subtitle2, ThemeColor, Title3,
};
use orbital::primitives::*;
use uf_product::primitives::Timestamp;

use crate::components::{ActionErrorBar, AdminOnly};
use crate::pages::iter_run::duration_words;
use crate::pages::schema::components::deletion_run_status_badge::DeletionRunStatusBadge;
use crate::server::{
    cancel_deletion_run, deletion_run_is_active, get_deletion_run, get_deletion_run_failure,
    get_deletion_run_summary, list_deletion_run_steps, provide_viewer_admin, retry_deletion_steps,
    use_viewer_admin, DeletionCancelResult, DeletionFailureView, DeletionRunDetail,
    DeletionStepView, DeletionSummaryRow,
};

use cancel_dialog::CancelDeletionDialog;
use outside_card::DeletionOutsideCard;
use summary_card::DeletionSummaryCard;

/// Stepper states for Requested › Removing records in Valence › Outside Valence › Done.
fn stepper_statuses(status: &str) -> [StepStatus; 4] {
    use StepStatus::{Active, Done, Failed, Pending, Skipped};
    match status {
        "processing" | "running" => [Done, Active, Pending, Pending],
        "completed" => [Done, Done, Done, Done],
        "failed" => [Done, Failed, Pending, Pending],
        "cancelled" => [Done, Skipped, Skipped, Skipped],
        _ => [Done, Active, Pending, Pending],
    }
}

/// The message under "Removing records in Valence".
fn removing_message(run: &DeletionRunDetail) -> String {
    let done = run.run.completed_steps;
    let total = run.run.total_steps;
    match run.run.status.as_str() {
        "failed" => format!("Stopped at {done} of {total} steps"),
        "cancelled" => format!("Cancelled at {done} of {total} steps"),
        "queued" | "pending" | "scanning" => "Waiting to start".to_string(),
        _ => format!("{done} of {total} steps"),
    }
}

/// "Expected to finish" in words.
fn expected_finish(run: &DeletionRunDetail) -> String {
    match run.run.status.as_str() {
        "completed" => "Finished".to_string(),
        "cancelled" => "Won't finish".to_string(),
        "failed" => "Waiting on a retry".to_string(),
        "queued" | "pending" | "scanning" => "Once it starts".to_string(),
        _ => match run.eta_seconds {
            Some(secs) => format!("In {}", duration_words(secs)),
            None => "Working out the pace".to_string(),
        },
    }
}

/// "6 of 8 done", "21 of 37 done, 1 failed".
fn steps_fact(run: &DeletionRunDetail) -> String {
    let base = format!(
        "{} of {} done",
        run.run.completed_steps, run.run.total_steps
    );
    if run.run.failed_steps > 0 {
        format!("{base}, {} failed", run.run.failed_steps)
    } else {
        base
    }
}

/// Step action and status in words.
fn step_action_words(action: &str) -> &'static str {
    match action {
        "cascade_delete" => "Delete",
        "set_null" => "Clear link",
        "remove_edge" => "Remove link",
        _ => "Change",
    }
}

fn step_status_words(status: &str) -> &'static str {
    match status {
        "pending" | "queued" => "Waiting",
        "processing" | "running" => "Working",
        "completed" => "Done",
        "failed" => "Failed",
        "skipped" | "cancelled" => "Skipped",
        _ => "Unknown",
    }
}

#[component]
fn Fact(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <Flex vertical=true gap=FlexGap::Small>
            <Caption1 color=ThemeColor::NeutralForeground3>{label}</Caption1>
            <div>{children()}</div>
        </Flex>
    }
}

#[component]
pub fn ValenceDeletionRunPage() -> impl IntoView {
    provide_viewer_admin();
    let admin = use_viewer_admin();
    let params = use_params_map();
    let run_id = Memo::new(move |_| {
        params
            .get()
            .get("run_id")
            .map(|s| s.to_string())
            .unwrap_or_default()
    });

    // Each resource refetches on `tick`; its value is copied into a signal, and the page reads
    // the signals, so a refresh updates text in place without remounting the dialog or the
    // open accordion.
    let tick = RwSignal::new(0u32);
    let run_res = LocalResource::new(move || {
        let rid = run_id.get();
        let _ = tick.get();
        async move { get_deletion_run(rid).await }
    });
    let steps_res = LocalResource::new(move || {
        let rid = run_id.get();
        let _ = tick.get();
        async move { list_deletion_run_steps(rid).await }
    });
    let summary_res = LocalResource::new(move || {
        let rid = run_id.get();
        let _ = tick.get();
        async move { get_deletion_run_summary(rid).await }
    });
    let failure_res = LocalResource::new(move || {
        let rid = run_id.get();
        let _ = tick.get();
        async move { get_deletion_run_failure(rid).await }
    });

    let detail = RwSignal::new(None::<DeletionRunDetail>);
    let load_error = RwSignal::new(None::<ServerFnError>);
    let not_found = RwSignal::new(false);
    let steps = RwSignal::new(None::<Vec<DeletionStepView>>);
    let summary = RwSignal::new(None::<Vec<DeletionSummaryRow>>);
    let failure = RwSignal::new(None::<DeletionFailureView>);
    Effect::new(move |_| match run_res.get() {
        Some(Ok(Some(d))) => {
            detail.set(Some(d));
            load_error.set(None);
            not_found.set(false);
        }
        Some(Ok(None)) => not_found.set(true),
        Some(Err(e)) => load_error.set(Some(e)),
        None => {}
    });
    Effect::new(move |_| {
        if let Some(Ok(rows)) = steps_res.get() {
            steps.set(Some(rows));
        }
    });
    Effect::new(move |_| {
        if let Some(Ok(rows)) = summary_res.get() {
            summary.set(Some(rows));
        }
    });
    Effect::new(move |_| {
        if let Some(Ok(f)) = failure_res.get() {
            failure.set(f);
        }
    });

    let status = Signal::derive(move || detail.with(|d| d.as_ref().map(|d| d.run.status.clone())));
    let active = Signal::derive(move || status.get().is_some_and(|s| deletion_run_is_active(&s)));
    let failed = Signal::derive(move || status.get().as_deref() == Some("failed"));

    use_interval_fn(
        move || {
            if active.get_untracked() {
                tick.update(|n| *n += 1);
            }
        },
        2000,
    );

    let cancel_open = RwSignal::new(false);
    let cancel_action = Action::new(move |(rid, reason): &(String, String)| {
        let (rid, reason) = (rid.clone(), reason.clone());
        async move { cancel_deletion_run(rid, reason).await }
    });
    let retry_action = Action::new(move |rid: &String| {
        let rid = rid.clone();
        async move { retry_deletion_steps(rid).await }
    });
    Effect::new(move |_| {
        let cancelled = matches!(cancel_action.value().get(), Some(Ok(_)));
        let retried = matches!(retry_action.value().get(), Some(Ok(_)));
        if cancelled || retried {
            tick.update(|n| *n += 1);
        }
    });

    let statuses = move |i: usize| {
        Signal::derive(move || {
            status
                .get()
                .map_or(StepStatus::Pending, |s| stepper_statuses(&s)[i])
        })
    };
    let requested_message = Signal::derive(move || {
        detail
            .with(|d| d.as_ref().map(|d| format!("by {}", d.requested_by)))
            .unwrap_or_default()
    });
    let removing = Signal::derive(move || {
        detail
            .with(|d| d.as_ref().map(removing_message))
            .unwrap_or_default()
    });
    let done_steps = Signal::derive(move || {
        detail
            .with(|d| d.as_ref().map(|d| d.run.completed_steps))
            .unwrap_or(0)
    });
    let due_at = Signal::derive(move || detail.with(|d| d.as_ref().and_then(|d| d.due_at.clone())));
    let open_steps = RwSignal::new(HashSet::<String>::new());

    view! {
        <ContentContainer data_testid="valence-deletion-run-page">
            <Flex vertical=true gap=FlexGap::Large>
                <div id="valence-deletion-run-back">
                    <Breadcrumb>
                        <BreadcrumbItem>
                            <BreadcrumbButton href="/valence/deletions">"Deletions"</BreadcrumbButton>
                        </BreadcrumbItem>
                        <BreadcrumbDivider />
                        <BreadcrumbItem>
                            <BreadcrumbButton current=true>
                                {move || detail.with(|d| d.as_ref().map(|d| d.what.clone())).unwrap_or_else(|| "Run".to_string())}
                            </BreadcrumbButton>
                        </BreadcrumbItem>
                    </Breadcrumb>
                </div>

                <div id="valence-deletion-run-header">
                    {move || {
                        if not_found.get() {
                            return view! {
                                <MessageBar intent=MessageBarIntent::Warning>"Run not found"</MessageBar>
                            }
                            .into_any();
                        }
                        if let Some(e) = load_error.get() {
                            return view! {
                                <ActionErrorBar error=e verb="open this run" doing="Opening this run" />
                            }
                            .into_any();
                        }
                        match detail.get() {
                            Some(d) => view! {
                                <Flex align=FlexAlign::Center gap=FlexGap::Medium>
                                    <Title3>{format!("Deleting {}", d.what)}</Title3>
                                    <DeletionRunStatusBadge status=d.run.status.clone() />
                                </Flex>
                            }
                            .into_any(),
                            None => view! {
                                <Skeleton><SkeletonItem width="360px" height="28px" /></Skeleton>
                            }
                            .into_any(),
                        }
                    }}
                </div>

                {move || failed.get().then(|| failure.get()).flatten().map(|f| view! {
                    <div data-testid="valence-deletion-run-failure">
                        <MessageBar intent=MessageBarIntent::Error>
                            <MessageBarBody>
                                <MessageBarTitle>{format!("Stopped at the {} step: a record couldn't be deleted", f.table)}</MessageBarTitle>
                                {format!("{} {}", f.message, f.next_step)}
                            </MessageBarBody>
                        </MessageBar>
                    </div>
                })}

                <div id="valence-deletion-run-progress">
                    <Card>
                        <CardHeader>
                            <Subtitle2>"Progress"</Subtitle2>
                        </CardHeader>
                        <CardContent>
                            <Flex vertical=true gap=FlexGap::Large>
                                <div data-testid="valence-deletion-run-stepper">
                                    <Stepper vertical=false>
                                        <Step slot:steps label="Requested" status=statuses(0) message=requested_message />
                                        <Step slot:steps label="Removing records in Valence" status=statuses(1) message=removing />
                                        <Step slot:steps label="Outside Valence" status=statuses(2) />
                                        <Step slot:steps label="Done" status=statuses(3) />
                                    </Stepper>
                                </div>
                                {move || match detail.get() {
                                    None => view! {
                                        <Skeleton><SkeletonItem width="100%" height="96px" /></Skeleton>
                                    }
                                    .into_any(),
                                    Some(d) => {
                                        let reason = match (d.reason.clone(), d.ticket.clone()) {
                                            (Some(r), Some(t)) => format!("{r} (ticket {t})"),
                                            (Some(r), None) => r,
                                            (None, Some(t)) => format!("Ticket {t}"),
                                            (None, None) => "No reason given".to_string(),
                                        };
                                        let expected = expected_finish(&d);
                                        let steps_text = steps_fact(&d);
                                        let cancel_note = d.cancel_reason.clone().map(|why| format!(
                                            "Cancelled by {}: {why}",
                                            d.cancelled_by.clone().unwrap_or_else(|| "an admin".to_string())
                                        ));
                                        view! {
                                            <div data-testid="valence-deletion-run-facts">
                                                <AutoGrid min="240px">
                                                    <Fact label="Requested by">
                                                        <Persona config=PersonaConfig::named(d.requested_by.clone()) />
                                                    </Fact>
                                                    <Fact label="Reason"><Body1>{reason}</Body1></Fact>
                                                    <Fact label="Requested">
                                                        <Timestamp value=d.run.requested_at.clone() />
                                                    </Fact>
                                                    <Fact label="Must finish by">
                                                        {d.due_at.clone().map(|due| view! {
                                                            <Body1>
                                                                <Timestamp value=due style=TimestampStyle::Date />
                                                                ", 30 days after the request"
                                                            </Body1>
                                                        })}
                                                    </Fact>
                                                    <Fact label="Expected to finish"><Body1>{expected}</Body1></Fact>
                                                    <Fact label="Steps"><Body1>{steps_text}</Body1></Fact>
                                                </AutoGrid>
                                                {cancel_note.map(|note| view! {
                                                    <Caption1 color=ThemeColor::NeutralForeground3>{note}</Caption1>
                                                })}
                                            </div>
                                        }
                                        .into_any()
                                    }
                                }}
                                <div id="valence-deletion-run-cancel">
                                    <Show when=move || active.get() || failed.get()>
                                        <AdminOnly what="Cancelling or retrying a deletion">
                                            <Flex gap=FlexGap::Small>
                                                <Show when=move || active.get()>
                                                    <div data-testid="valence-deletion-cancel-button">
                                                        <Button
                                                            appearance=ButtonAppearance::Secondary
                                                            disabled=Signal::derive(move || cancel_action.pending().get())
                                                            on_click=Callback::new(move |_| cancel_open.set(true))
                                                        >
                                                            "Cancel deletion"
                                                        </Button>
                                                    </div>
                                                </Show>
                                                <Show when=move || failed.get()>
                                                    <div data-testid="valence-deletion-retry-button">
                                                        <Button
                                                            appearance=ButtonAppearance::Primary
                                                            disabled=Signal::derive(move || retry_action.pending().get())
                                                            on_click=Callback::new(move |_| {
                                                                retry_action.dispatch(run_id.get_untracked());
                                                            })
                                                        >
                                                            "Retry failed steps"
                                                        </Button>
                                                    </div>
                                                </Show>
                                            </Flex>
                                        </AdminOnly>
                                    </Show>
                                    {move || cancel_action.value().get().map(|r| match r {
                                        Ok(DeletionCancelResult { completed_steps, remaining_steps }) => view! {
                                            <div data-testid="valence-deletion-cancel-result">
                                                <MessageBar intent=MessageBarIntent::Success>
                                                    <MessageBarBody>
                                                        <MessageBarTitle>"Deletion cancelled"</MessageBarTitle>
                                                        {format!(
                                                            "{completed_steps} steps were already done and stay deleted. The other {remaining_steps} won't run. The run shows as Cancelled."
                                                        )}
                                                    </MessageBarBody>
                                                </MessageBar>
                                            </div>
                                        }
                                        .into_any(),
                                        Err(e) => view! {
                                            <ActionErrorBar error=e verb="cancel deletions" doing="Cancelling a deletion" />
                                        }
                                        .into_any(),
                                    })}
                                    {move || retry_action.value().get().map(|r| match r {
                                        Ok(n) => view! {
                                            <div data-testid="valence-deletion-retry-result">
                                                <MessageBar intent=MessageBarIntent::Success>
                                                    <MessageBarBody>
                                                        <MessageBarTitle>"Retrying"</MessageBarTitle>
                                                        {format!("{n} failed steps are running again. The steps already done stay done.")}
                                                    </MessageBarBody>
                                                </MessageBar>
                                            </div>
                                        }
                                        .into_any(),
                                        Err(e) => view! {
                                            <ActionErrorBar error=e verb="retry deletions" doing="Retrying a deletion" />
                                        }
                                        .into_any(),
                                    })}
                                </div>
                            </Flex>
                        </CardContent>
                    </Card>
                </div>

                <DeletionSummaryCard rows=Signal::derive(move || summary.get()) />
                <DeletionOutsideCard />

                <div id="valence-deletion-run-steps" data-testid="valence-deletion-run-steps">
                    <Card>
                        <CardContent>
                            <Accordion open_items=open_steps collapsible=true>
                                <AccordionItem value="steps">
                                    <AccordionHeader slot>
                                        {move || format!("Every step ({})", steps.with(|s| s.as_ref().map_or(0, Vec::len)))}
                                    </AccordionHeader>
                                    {move || match steps.get() {
                                        None => view! { <Skeleton><SkeletonItem width="100%" height="64px" /></Skeleton> }.into_any(),
                                        Some(rows) => view! {
                                            <Flex vertical=true gap=FlexGap::Small>
                                                <Table>
                                                    <TableHeader>
                                                        <TableRow>
                                                            <TableHeaderCell>"Action"</TableHeaderCell>
                                                            <TableHeaderCell>"Schema"</TableHeaderCell>
                                                            <TableHeaderCell>"Record"</TableHeaderCell>
                                                            <TableHeaderCell>"Status"</TableHeaderCell>
                                                        </TableRow>
                                                    </TableHeader>
                                                    <TableBody>
                                                        {rows.into_iter().map(|s| view! {
                                                            <TableRow>
                                                                <TableCell>{step_action_words(&s.action)}</TableCell>
                                                                <TableCell><code>{s.record_table.clone()}</code></TableCell>
                                                                <TableCell><code>{s.record_id.clone()}</code></TableCell>
                                                                <TableCell>{step_status_words(&s.status)}</TableCell>
                                                            </TableRow>
                                                        }).collect_view()}
                                                    </TableBody>
                                                </Table>
                                                <Caption1 color=ThemeColor::NeutralForeground3>
                                                    {move || if admin.get() == Some(true) {
                                                        "Visible in full to ValenceAdmin."
                                                    } else {
                                                        "Record ids are shortened for people without ValenceAdmin."
                                                    }}
                                                </Caption1>
                                            </Flex>
                                        }
                                        .into_any(),
                                    }}
                                </AccordionItem>
                            </Accordion>
                        </CardContent>
                    </Card>
                </div>
            </Flex>

            <CancelDeletionDialog
                open=cancel_open
                done_steps=done_steps
                due_at=due_at
                on_confirm=Callback::new(move |reason: String| {
                    cancel_action.dispatch((run_id.get_untracked(), reason));
                })
            />
        </ContentContainer>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::DeletionRunView;

    fn run(status: &str, eta: Option<i64>) -> DeletionRunDetail {
        DeletionRunDetail {
            run: DeletionRunView {
                run_id: "r".into(),
                root_table: "user".into(),
                root_record_id: "u1".into(),
                status: status.into(),
                total_steps: 8,
                completed_steps: 6,
                failed_steps: 0,
                requested_at: "2026-11-01T10:00:00Z".into(),
            },
            what: "Lucas's account".into(),
            requested_by: "Ines".into(),
            reason: None,
            ticket: None,
            due_at: None,
            cancelled_by: None,
            cancelled_at: None,
            cancel_reason: None,
            eta_seconds: eta,
        }
    }

    #[test]
    fn stepper_follows_the_run() {
        assert_eq!(stepper_statuses("processing")[1], StepStatus::Active);
        assert_eq!(stepper_statuses("completed")[3], StepStatus::Done);
        assert_eq!(stepper_statuses("failed")[1], StepStatus::Failed);
        assert_eq!(stepper_statuses("cancelled")[2], StepStatus::Skipped);
    }

    #[test]
    fn facts_read_as_words() {
        assert_eq!(removing_message(&run("processing", None)), "6 of 8 steps");
        assert_eq!(
            removing_message(&run("cancelled", None)),
            "Cancelled at 6 of 8 steps"
        );
        assert_eq!(
            expected_finish(&run("processing", Some(120))),
            "In about 2 minutes"
        );
        assert_eq!(expected_finish(&run("cancelled", None)), "Won't finish");
        assert_eq!(steps_fact(&run("processing", None)), "6 of 8 done");
        assert_eq!(step_action_words("remove_edge"), "Remove link");
        assert_eq!(step_status_words("processing"), "Working");
    }
}
