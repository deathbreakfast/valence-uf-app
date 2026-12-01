//! "Outside Valence": what a deletion run doesn't remove itself, and who does.

use leptos::prelude::*;
use orbital::components::{Card, CardContent};
use orbital::primitives::*;

use crate::components::ValenceHelpCardHeader;

/// Places user data lives that a run doesn't reach, with what happens there and when.
/// Hosts will register more rows later; these three hold on every host today.
pub const OUTSIDE_VALENCE_ROWS: [(&str, &str, &str); 3] = [
    (
        "Spectra events",
        "Events that name these records are dropped by Spectra's own retention.",
        "Spectra's retention",
    ),
    (
        "Search and page caches",
        "Cleared when each record is deleted.",
        "With each step",
    ),
    (
        "Database backups",
        "Not reached. Backups age out on the host's schedule.",
        "Host's backup policy",
    ),
];

/// The run page's "Outside Valence" card.
#[component]
pub fn DeletionOutsideCard() -> impl IntoView {
    view! {
        <div id="valence-deletion-run-outside" data-testid="valence-deletion-run-outside">
            <Card>
                <ValenceHelpCardHeader
                    title="Outside Valence"
                    description="What this run doesn't delete itself, and who does."
                />
                <CardContent>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHeaderCell>"Where"</TableHeaderCell>
                                <TableHeaderCell>"What happens"</TableHeaderCell>
                                <TableHeaderCell>"When"</TableHeaderCell>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {OUTSIDE_VALENCE_ROWS
                                .iter()
                                .map(|(place, what, when)| view! {
                                    <TableRow>
                                        <TableCell>{*place}</TableCell>
                                        <TableCell>{*what}</TableCell>
                                        <TableCell>{*when}</TableCell>
                                    </TableRow>
                                })
                                .collect_view()}
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
}
