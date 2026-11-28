//! Confirm "Delete this record": what goes with it, why, and the date it must finish by.

use leptos::prelude::*;
use orbital::components::{Body1, Caption1, DialogSize, ThemeColor};
use orbital::primitives::*;
use uf_product::primitives::Timestamp;

use crate::components::server_error_sentence;
use crate::pages::deletion_run::DeletionSummaryTable;
use crate::server::{get_deletion_plan_preview, short_id};

/// What the dialog hands back: the reason and an optional ticket.
pub type DeletionRequestInput = (String, Option<String>);

/// "Delete 5 records", "Delete 1 record".
fn delete_button_label(records: u64) -> String {
    match records {
        0 => "Delete this record".to_string(),
        1 => "Delete 1 record".to_string(),
        n => format!("Delete {n} records"),
    }
}

#[component]
pub fn QueueDeletionDialog(
    open: RwSignal<bool>,
    schema_name: String,
    entity_id: String,
    on_confirm: Callback<DeletionRequestInput>,
) -> impl IntoView {
    let target = StoredValue::new((schema_name, entity_id));
    // The dialog's own resource: it loads when the dialog opens and nothing outside reads it.
    let preview = LocalResource::new(move || {
        let is_open = open.get();
        let (schema, id) = target.get_value();
        async move {
            if is_open {
                Some(get_deletion_plan_preview(schema, id).await)
            } else {
                None
            }
        }
    });
    let records = Signal::derive(move || match preview.get() {
        Some(Some(Ok(p))) => p.records,
        _ => 0,
    });

    let reason = RwSignal::new(String::new());
    let ticket = RwSignal::new(String::new());
    let missing = RwSignal::new(false);

    let confirm = move |_| {
        let why = reason.get_untracked().trim().to_string();
        if why.is_empty() {
            missing.set(true);
            return;
        }
        let ticket_text = ticket.get_untracked().trim().to_string();
        missing.set(false);
        open.set(false);
        reason.set(String::new());
        ticket.set(String::new());
        on_confirm.run((why, (!ticket_text.is_empty()).then_some(ticket_text)));
    };

    view! {
        <Dialog open=open>
            <DialogSurface size=DialogSize::Medium>
                <DialogBody>
                    <DialogTitle>"Delete this record?"</DialogTitle>
                    <DialogContent>
                        <div data-testid="valence-queue-deletion-dialog">
                            <Flex vertical=true gap=FlexGap::Medium>
                                <Body1>
                                    {move || {
                                        let (schema, id) = target.get_value();
                                        format!("{schema} {} and the records that depend on it.", short_id(&id))
                                    }}
                                </Body1>
                                <div data-testid="valence-queue-deletion-preview">
                                    {move || match preview.get() {
                                        Some(Some(Ok(p))) => view! {
                                            <Flex vertical=true gap=FlexGap::Small>
                                                <DeletionSummaryTable rows=p.rows.clone() progress=false />
                                                <Body1>
                                                    "It must finish within 30 days, by "
                                                    <Timestamp value=p.due_by.clone() style=TimestampStyle::Date />
                                                    "."
                                                </Body1>
                                            </Flex>
                                        }
                                        .into_any(),
                                        Some(Some(Err(e))) => view! {
                                            <MessageBar intent=MessageBarIntent::Warning>
                                                <MessageBarBody>
                                                    {format!("Valence couldn't list what goes with it: {}", server_error_sentence(&e))}
                                                </MessageBarBody>
                                            </MessageBar>
                                        }
                                        .into_any(),
                                        _ => view! {
                                            <Skeleton><SkeletonItem width="100%" height="96px" /></Skeleton>
                                        }
                                        .into_any(),
                                    }}
                                </div>
                                <Field label="Reason" required=true>
                                    <div data-testid="valence-queue-deletion-reason">
                                        <Textarea
                                            bind=reason
                                            appearance=TextareaAppearance {
                                                placeholder: "Shown to reviewers on the run page".into(),
                                                ..Default::default()
                                            }
                                            aria_invalid=Signal::derive(move || missing.get())
                                        />
                                    </div>
                                </Field>
                                {move || missing.get().then(|| view! {
                                    <Caption1>"Say why it's being deleted."</Caption1>
                                })}
                                <Field label="Ticket (optional)">
                                    <div data-testid="valence-queue-deletion-ticket">
                                        <Input
                                            bind=ticket
                                            appearance=InputAppearance {
                                                placeholder: "Shown on the run page".into(),
                                                ..Default::default()
                                            }
                                        />
                                    </div>
                                </Field>
                                <Caption1 color=ThemeColor::NeutralForeground3>"Recorded with your name."</Caption1>
                            </Flex>
                        </div>
                    </DialogContent>
                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            on_click=Callback::new(move |_| open.set(false))
                        >
                            "Keep it"
                        </Button>
                        <div data-testid="valence-queue-deletion-confirm">
                            <Button appearance=ButtonAppearance::Danger on_click=Callback::new(confirm)>
                                {move || delete_button_label(records.get())}
                            </Button>
                        </div>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::delete_button_label;

    #[test]
    fn button_counts_the_records() {
        assert_eq!(delete_button_label(5), "Delete 5 records");
        assert_eq!(delete_button_label(1), "Delete 1 record");
        assert_eq!(delete_button_label(0), "Delete this record");
    }
}
