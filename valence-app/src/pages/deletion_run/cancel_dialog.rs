//! Confirm a deletion cancel: what stays deleted, the due date, and a required reason.

use leptos::prelude::*;
use orbital::components::{Body1, Caption1, DialogSize, ThemeColor};
use orbital::primitives::*;
use uf_product::primitives::Timestamp;

/// Asks why before cancelling. `on_confirm` gets the trimmed reason.
#[component]
pub fn CancelDeletionDialog(
    open: RwSignal<bool>,
    /// Steps already done; those records stay deleted.
    done_steps: Signal<i64>,
    /// RFC 3339 instant the deletion must finish by.
    due_at: Signal<Option<String>>,
    on_confirm: Callback<String>,
) -> impl IntoView {
    let reason = RwSignal::new(String::new());
    let missing = RwSignal::new(false);

    let confirm = move |_| {
        let text = reason.get_untracked().trim().to_string();
        if text.is_empty() {
            missing.set(true);
            return;
        }
        missing.set(false);
        open.set(false);
        reason.set(String::new());
        on_confirm.run(text);
    };

    view! {
        <Dialog open=open>
            <DialogSurface size=DialogSize::Small>
                <DialogBody>
                    <DialogTitle>"Cancel this deletion?"</DialogTitle>
                    <DialogContent>
                        <div data-testid="valence-deletion-cancel-dialog">
                            <Flex vertical=true gap=FlexGap::Medium>
                                <Body1>
                                    {move || format!(
                                        "Valence stops before the next step. The {} steps already done stay done: those records are gone and cancelling doesn't bring them back.",
                                        done_steps.get()
                                    )}
                                </Body1>
                                {move || due_at.get().map(|due| view! {
                                    <MessageBar intent=MessageBarIntent::Warning>
                                        <MessageBarBody>
                                            "This deletion must finish by "
                                            <Timestamp value=due style=TimestampStyle::Date />
                                            ". If you cancel, someone has to start a new deletion before then."
                                        </MessageBarBody>
                                    </MessageBar>
                                })}
                                <Field label="Why are you cancelling?" required=true>
                                    <div data-testid="valence-deletion-cancel-reason">
                                        <Textarea bind=reason aria_invalid=Signal::derive(move || missing.get()) />
                                    </div>
                                </Field>
                                {move || missing.get().then(|| view! {
                                    <Caption1>"Say why it's being cancelled."</Caption1>
                                })}
                                <Caption1 color=ThemeColor::NeutralForeground3>"Recorded with your name."</Caption1>
                            </Flex>
                        </div>
                    </DialogContent>
                    <DialogActions>
                        <Button
                            appearance=ButtonAppearance::Secondary
                            on_click=Callback::new(move |_| open.set(false))
                        >
                            "Keep deleting"
                        </Button>
                        <div data-testid="valence-deletion-cancel-confirm">
                            <Button appearance=ButtonAppearance::Danger on_click=Callback::new(confirm)>
                                "Cancel deletion"
                            </Button>
                        </div>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}
