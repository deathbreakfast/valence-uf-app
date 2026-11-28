use leptos::prelude::*;
use leptos_router::components::A;
use orbital::components::{Card, CardContent};
use orbital::primitives::*;
use turf::inline_style_sheet_values;

use crate::components::{download_text_file, ActionErrorBar, AdminOnly, ValenceHelpCardHeader};
use crate::server::{delete_entity_queue, EntityRecord};

use super::queue_deletion_dialog::{DeletionRequestInput, QueueDeletionDialog};

#[component]
pub fn EntityQuickActionsCard(schema_name: String, record: EntityRecord) -> impl IntoView {
    let (style_sheet, class_names) = inline_style_sheet_values! {
        .Card { width: 100%; margin: 0; }
        .Actions { display: flex; gap: 8px; flex-wrap: wrap; }
    };

    let entity_id = record.id.clone();
    let schema_name_stored = StoredValue::new(schema_name.clone());
    let record_stored = StoredValue::new(record);

    let delete_open = RwSignal::new(false);
    let queue_action = Action::new(move |(reason, ticket): &DeletionRequestInput| {
        let schema = schema_name_stored.get_value();
        let id = record_stored.with_value(|r| r.id.clone());
        let (reason, ticket) = (reason.clone(), ticket.clone());
        async move { delete_entity_queue(schema, id, reason, ticket).await }
    });

    view! {
        <style>{style_sheet}</style>
        <div id="valence-entity-quick-actions" data-testid="valence-entity-quick-actions-card" style="width: 100%;">
            <Card class=class_names.card>
                <ValenceHelpCardHeader
                    title="Quick Actions"
                    description="Export downloads a JSON copy of this record. Delete this record queues its removal, and the records that depend on it."
                />
                <CardContent>
                    <Flex vertical=true gap=FlexGap::Medium>
                        <div class=class_names.actions>
                            <div id="valence-entity-export">
                            <Button
                                appearance=ButtonAppearance::Secondary
                                on_click=Callback::new(move |_| {
                                    let schema_name = schema_name_stored.get_value();
                                    let record = record_stored.get_value();
                                    let export = serde_json::json!({
                                        "schema": schema_name,
                                        "id": record.id,
                                        "values": record.values,
                                    });
                                    let json = serde_json::to_string_pretty(&export).unwrap_or_default();
                                    let filename = format!("{}.{}.json", schema_name, record.id);
                                    download_text_file(&filename, &json, "application/json");
                                })
                            >
                                "Export"
                            </Button>
                            </div>
                            <AdminOnly what="Deleting a record">
                                <div id="valence-entity-delete" data-testid="valence-entity-delete-button">
                                    <Button
                                        appearance=ButtonAppearance::Secondary
                                        disabled=Signal::derive(move || queue_action.pending().get())
                                        on_click=Callback::new(move |_| delete_open.set(true))
                                    >
                                        "Delete this record…"
                                    </Button>
                                </div>
                            </AdminOnly>
                        </div>
                        {move || queue_action.value().get().map(|r| match r {
                            Ok(run_id) => {
                                let href = valence_backend::valence_deletion_run_path(
                                    &schema_name_stored.get_value(),
                                    &run_id,
                                );
                                view! {
                                    <div data-testid="valence-entity-deletion-queued">
                                        <MessageBar intent=MessageBarIntent::Success>
                                            <MessageBarBody>
                                                <MessageBarTitle>"Deletion queued"</MessageBarTitle>
                                                "It has 30 days to finish. Follow it on the run page."
                                            </MessageBarBody>
                                            <MessageBarActions>
                                                <A href=href>
                                                    <Button appearance=ButtonAppearance::Secondary>"Open run"</Button>
                                                </A>
                                            </MessageBarActions>
                                        </MessageBar>
                                    </div>
                                }
                                .into_any()
                            }
                            Err(e) => view! {
                                <ActionErrorBar error=e verb="delete records" doing="Deleting a record" />
                            }
                            .into_any(),
                        })}
                    </Flex>
                </CardContent>
            </Card>
        </div>
        <QueueDeletionDialog
            open=delete_open
            schema_name=schema_name
            entity_id=entity_id
            on_confirm=Callback::new(move |input: DeletionRequestInput| {
                queue_action.dispatch(input);
            })
        />
    }
}
