//! "What gets removed": a run's steps grouped by schema, in words.

use leptos::prelude::*;
use orbital::components::{Card, CardContent, EmptyState};
use orbital::primitives::*;

use crate::components::ValenceHelpCardHeader;
use crate::server::DeletionSummaryRow;

/// Done when every step in the group finished, Failed when one failed, else Waiting.
fn group_badge(row: &DeletionSummaryRow) -> (&'static str, BadgeColor) {
    if row.failed > 0 {
        ("Failed", BadgeColor::Danger)
    } else if row.total > 0 && row.completed >= row.total {
        ("Done", BadgeColor::Success)
    } else {
        ("Waiting", BadgeColor::Subtle)
    }
}

/// Schema, What happens and Records for each group. `progress` adds "N of M" and a status
/// badge; the queue dialog's preview leaves it off.
#[component]
pub fn DeletionSummaryTable(rows: Vec<DeletionSummaryRow>, progress: bool) -> impl IntoView {
    view! {
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHeaderCell>"Schema"</TableHeaderCell>
                    <TableHeaderCell>"What happens"</TableHeaderCell>
                    <TableHeaderCell>"Records"</TableHeaderCell>
                    {progress.then(|| view! { <TableHeaderCell>"Status"</TableHeaderCell> })}
                </TableRow>
            </TableHeader>
            <TableBody>
                {rows
                    .into_iter()
                    .map(|row| {
                        let (label, color) = group_badge(&row);
                        let records = if progress {
                            format!("{} of {}", row.completed, row.total)
                        } else {
                            row.total.to_string()
                        };
                        view! {
                            <TableRow>
                                <TableCell><code>{row.table.clone()}</code></TableCell>
                                <TableCell>{row.what_happens.clone()}</TableCell>
                                <TableCell>{records}</TableCell>
                                {progress.then(|| view! {
                                    <TableCell>
                                        <Badge appearance=BadgeAppearance::Tint color=color>{label}</Badge>
                                    </TableCell>
                                })}
                            </TableRow>
                        }
                    })
                    .collect_view()}
            </TableBody>
        </Table>
    }
}

/// The run page's "What gets removed" card.
#[component]
pub fn DeletionSummaryCard(rows: Signal<Option<Vec<DeletionSummaryRow>>>) -> impl IntoView {
    view! {
        <div id="valence-deletion-run-summary" data-testid="valence-deletion-run-summary">
            <Card>
                <ValenceHelpCardHeader
                    title="What gets removed"
                    description="Grouped by schema, in the order Valence works through them."
                />
                <CardContent>
                    {move || match rows.get() {
                        None => view! { <Skeleton><SkeletonItem width="100%" height="64px" /></Skeleton> }.into_any(),
                        Some(rows) if rows.is_empty() => view! {
                            <EmptyState
                                message="Not planned yet"
                                description="Valence lists what goes with the record once the run starts."
                            />
                        }
                        .into_any(),
                        Some(rows) => view! { <DeletionSummaryTable rows=rows progress=true /> }.into_any(),
                    }}
                </CardContent>
            </Card>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::group_badge;
    use crate::server::DeletionSummaryRow;

    fn row(total: u64, completed: u64, failed: u64) -> DeletionSummaryRow {
        DeletionSummaryRow {
            table: "todo".into(),
            action: "delete".into(),
            what_happens: "Deleted".into(),
            total,
            completed,
            failed,
        }
    }

    #[test]
    fn group_status_reads_done_waiting_or_failed() {
        assert_eq!(group_badge(&row(2, 2, 0)).0, "Done");
        assert_eq!(group_badge(&row(2, 1, 0)).0, "Waiting");
        assert_eq!(group_badge(&row(2, 1, 1)).0, "Failed");
    }
}
