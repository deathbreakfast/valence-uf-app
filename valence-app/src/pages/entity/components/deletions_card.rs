use leptos::prelude::*;
use orbital::components::{Card, CardContent, EmptyState};
use orbital::primitives::*;
use uf_product::primitives::Timestamp;

use crate::components::{bordered_table_styles, ValenceHelpCardHeader};
use crate::pages::schema::components::deletion_run_status_badge::DeletionRunStatusBadge;
use crate::server::{short_id, DeletionRequest};

/// `requested_at` as sent today may still carry the JSON quotes; drop them so Timestamp parses.
fn bare_instant(raw: &str) -> String {
    raw.trim().trim_matches('"').to_string()
}

#[component]
pub fn EntityDeletionsCard(deletions: Vec<DeletionRequest>) -> impl IntoView {
    let deletions = StoredValue::new(deletions);
    let table_styles = bordered_table_styles();

    let (style_sheet, class_names) = turf::inline_style_sheet_values! {
        .Card { width: 100%; margin: 0; }
    };

    view! {
        <style>{style_sheet}</style>
        <style>{table_styles.sheet.clone()}</style>
        <div id="valence-entity-deletions" data-testid="valence-entity-deletions-card" style="width: 100%;">
            <Card class=class_names.card>
                <ValenceHelpCardHeader
                    title="Deletions"
                    description="Requests to remove this record."
                />
                <CardContent>
                    {move || {
                        let dels = deletions.get_value();
                        if dels.is_empty() {
                            view! {
                                <EmptyState message="No deletions for this record." />
                            }.into_any()
                        } else {
                            view! {
                                <div class=table_styles.table_scroller.clone()>
                                    <div class=table_styles.table_wrap.clone()>
                                        <Table class=table_styles.compact_table.clone()>
                                            <TableHeader>
                                                <TableRow>
                                                    <TableHeaderCell>"Request"</TableHeaderCell>
                                                    <TableHeaderCell>"Status"</TableHeaderCell>
                                                    <TableHeaderCell>"Requested"</TableHeaderCell>
                                                </TableRow>
                                            </TableHeader>
                                            <TableBody>
                                                <For
                                                    each=move || deletions.get_value()
                                                    key=|d| d.id.clone()
                                                    let:d
                                                >
                                                    <TableRow>
                                                        <TableCell>
                                                            <code class=table_styles.code.clone() title=d.id.clone()>{short_id(&d.id)}</code>
                                                        </TableCell>
                                                        <TableCell>
                                                            <DeletionRunStatusBadge status=d.status.clone() />
                                                        </TableCell>
                                                        <TableCell>
                                                            <Timestamp value=bare_instant(&d.requested_at) />
                                                        </TableCell>
                                                    </TableRow>
                                                </For>
                                            </TableBody>
                                        </Table>
                                    </div>
                                </div>
                            }.into_any()
                        }
                    }}
                </CardContent>
            </Card>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::bare_instant;

    #[test]
    fn quoted_instants_lose_their_quotes() {
        assert_eq!(
            bare_instant("\"2026-11-01T10:00:00Z\""),
            "2026-11-01T10:00:00Z"
        );
        assert_eq!(bare_instant("2026-11-01T10:00:00Z"), "2026-11-01T10:00:00Z");
    }
}
