use leptos::prelude::*;
use leptos_router::components::A;
use orbital::primitives::*;
use uf_product::primitives::Timestamp;

use crate::server::DeletionRunDetail;

use super::deletion_run_status_badge::DeletionRunStatusBadge;

/// "6 of 8 steps".
pub fn deletion_steps_progress(done: i64, total: i64) -> String {
    format!("{done} of {total} steps")
}

/// One deletion run in the schema page's Deletions card.
#[component]
pub fn DeletionRunRow(run: DeletionRunDetail) -> impl IntoView {
    let href = valence_backend::valence_deletion_run_path(&run.run.root_table, &run.run.run_id);
    let progress = deletion_steps_progress(
        run.run.completed_steps + run.run.failed_steps,
        run.run.total_steps,
    );

    view! {
        <TableRow>
            <TableCell>
                <A href=href>{run.what.clone()}</A>
            </TableCell>
            <TableCell><DeletionRunStatusBadge status=run.run.status.clone() /></TableCell>
            <TableCell>{progress}</TableCell>
            <TableCell><Timestamp value=run.run.requested_at.clone() /></TableCell>
            <TableCell>
                {run.due_at.clone().map(|due| view! { <Timestamp value=due style=TimestampStyle::Date /> })}
            </TableCell>
        </TableRow>
    }
}
