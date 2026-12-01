//! Deletion runs: list, detail, summary, failure, cancel, retry, and queueing a record's
//! deletion from its page.

use leptos::prelude::*;
use orbital_paging::{Page, PageRequest};
use serde::{Deserialize, Serialize};
#[cfg(feature = "ssr")]
use valence_backend::{
    clamp_deletion_list_limit, deletion_run_view_from_value, normalize_entity_id_for_lookup,
    validate_entity_id, validate_run_id, validate_schema_name,
};

#[cfg(feature = "ssr")]
use super::helpers::require_session;
#[cfg(feature = "ssr")]
use super::registry::resolve_schema_table_name;
use valence_backend::{DeletionRunView, DeletionStepView};

/// Days a deletion has to finish in, counted from the request.
pub const DELETION_DUE_DAYS: i64 = 30;

/// Longest reason a deletion request or cancel accepts, in characters.
pub const DELETION_REASON_MAX_CHARS: usize = 500;

/// Longest ticket reference a deletion request accepts, in characters.
pub const DELETION_TICKET_MAX_CHARS: usize = 100;

/// Runs read when the deletions list filters and pages.
const DELETION_LIST_SCAN: u32 = 200;

/// A deletion run with the words the pages show: who it's for, who asked, why, and by when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletionRunDetail {
    /// Counters and ids from the run row.
    pub run: DeletionRunView,
    /// What is being deleted: a person's account, "A todo: <title>", or schema and short id.
    pub what: String,
    /// Display name of whoever asked for the deletion.
    pub requested_by: String,
    /// Why it was asked for.
    pub reason: Option<String>,
    /// Support or request ticket, when there is one.
    pub ticket: Option<String>,
    /// RFC 3339 instant the run must finish by.
    pub due_at: Option<String>,
    /// Display name of whoever cancelled the run.
    pub cancelled_by: Option<String>,
    /// RFC 3339 instant the run was cancelled.
    pub cancelled_at: Option<String>,
    /// Why the run was cancelled.
    pub cancel_reason: Option<String>,
    /// Seconds left at the current rate, while records are being removed.
    pub eta_seconds: Option<i64>,
}

/// One row of "What gets removed": a table, what happens to its records, and progress.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletionSummaryRow {
    /// The table whose records the steps touch.
    pub table: String,
    /// `delete` or `unrelate`.
    pub action: String,
    /// What happens, in words.
    pub what_happens: String,
    /// Steps (records) in the group.
    pub total: u64,
    /// Steps that finished.
    pub completed: u64,
    /// Steps that failed.
    pub failed: u64,
}

/// Why a failed run stopped, with record values and ids removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletionFailureView {
    /// The failing table.
    pub table: String,
    /// `restrict_violation`, `backend_error` or `privacy_deny`.
    pub kind: String,
    /// What went wrong.
    pub message: String,
    /// What to do next, in words.
    pub next_step: String,
}

/// What a cancel stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletionCancelResult {
    /// Steps already done; those records stay deleted.
    pub completed_steps: i64,
    /// Steps skipped by the cancel.
    pub remaining_steps: i64,
}

/// What deleting a record would remove, before it's queued.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletionPlanPreview {
    /// Grouped by table, in the order Valence works through them.
    pub rows: Vec<DeletionSummaryRow>,
    /// Records that would be deleted.
    pub records: u64,
    /// RFC 3339 instant a deletion queued now must finish by.
    pub due_by: String,
}

/// The status words the deletion pages show for a stored run status.
pub fn deletion_status_label(status: &str) -> &'static str {
    match status {
        "queued" | "pending" | "scanning" => "Waiting to start",
        "processing" | "running" => "Removing records",
        "completed" => "Done",
        "failed" => "Failed",
        "cancelled" => "Cancelled",
        _ => "Unknown",
    }
}

/// Whether a run is still waiting or removing records (Cancel applies).
pub fn deletion_run_is_active(status: &str) -> bool {
    matches!(
        status,
        "queued" | "pending" | "scanning" | "processing" | "running"
    )
}

/// Whether a run with `status` belongs on the list tab `tab` (`all`, `in_progress`, `failed`,
/// `done`).
pub fn deletion_tab_matches(tab: &str, status: &str) -> bool {
    match tab {
        "in_progress" => deletion_run_is_active(status),
        "failed" => status == "failed",
        "done" => status == "completed",
        _ => true,
    }
}

/// Whether a run matches the list's search text, on person, record and reason.
pub fn deletion_matches_search(detail: &DeletionRunDetail, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    [
        Some(detail.what.as_str()),
        Some(detail.requested_by.as_str()),
        Some(detail.run.root_record_id.as_str()),
        Some(detail.run.root_table.as_str()),
        detail.reason.as_deref(),
        detail.ticket.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|field| field.to_lowercase().contains(&query))
}

/// "What happens" for a group of steps: the root's own records, records deleted with it, or
/// records that stay and lose their link.
pub fn deletion_what_happens(table: &str, action: &str, root_table: &str) -> String {
    match action {
        "delete" if table == root_table => "Deleted".to_string(),
        "delete" => "Deleted with it".to_string(),
        _ => format!("Link removed; the {table} records stay"),
    }
}

/// What to do about a failure, by kind.
pub fn deletion_failure_next_step(kind: &str) -> &'static str {
    match kind {
        "restrict_violation" => "Remove or reassign the records that still point here, then retry the failed steps.",
        "privacy_deny" => "The requester's delete policy refused this step. Check the schema's delete policy, then retry the failed steps.",
        _ => "Valence couldn't write the change. Check the database, then retry the failed steps.",
    }
}

/// The run label when nothing better is readable: schema and a short id.
pub fn deletion_fallback_label(table: &str, record_id: &str) -> String {
    format!("{table} {}", super::session::short_id(record_id))
}

/// "A todo: <title>" or "An account: <title>".
pub fn deletion_titled_label(table: &str, title: &str) -> String {
    let article = match table.chars().next() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "An",
        _ => "A",
    };
    format!("{article} {table}: {title}")
}

#[cfg(feature = "ssr")]
fn json_text(row: &serde_json::Value, key: &str) -> Option<String> {
    match row.get(key)? {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
        serde_json::Value::Null | serde_json::Value::String(_) => None,
        other => Some(other.to_string().trim_matches('"').to_string()),
    }
}

#[cfg(feature = "ssr")]
fn parse_instant(text: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    chrono::DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|t| t.with_timezone(&chrono::Utc))
}

/// What a run deletes, in words, read under the viewer so read policies decide what shows.
#[cfg(feature = "ssr")]
async fn deletion_what_label(table: &str, record_id: &str, viewer: &valence::Valence) -> String {
    use valence::query::QueryCore;

    if table == "user" {
        let name = super::session::load_user_label(record_id, viewer).await;
        return format!("{name}'s account");
    }
    let entity = QueryCore::get_entity(
        table,
        record_id,
        viewer,
        valence::use_!(r#"In the **Valence ops console**, on the **deletions** list and run pages, we **read the record a deletion is for** so the page can name it by its title. Only records the viewer's read policy allows are named; others show their schema and a short id."#),
    )
    .await
    .ok()
    .flatten();
    let title = entity.and_then(|e| {
        ["title", "name"].iter().find_map(|key| {
            e.data
                .get(*key)
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
    });
    match title {
        Some(title) => deletion_titled_label(table, &title),
        None => deletion_fallback_label(table, record_id),
    }
}

#[cfg(feature = "ssr")]
async fn deletion_detail_from_row(
    row: &serde_json::Value,
    viewer: &valence::Valence,
) -> Option<DeletionRunDetail> {
    let run = deletion_run_view_from_value(row)?;
    let what = deletion_what_label(&run.root_table, &run.root_record_id, viewer).await;
    let requested_by = match row.get("requested_by") {
        Some(raw) => super::session::actor_display_name(raw, viewer).await,
        None => "Unknown".to_string(),
    };
    let cancelled_by = match row.get("cancelled_by") {
        Some(raw) if !raw.is_null() => Some(super::session::actor_display_name(raw, viewer).await),
        _ => None,
    };
    let requested = parse_instant(&run.requested_at);
    // Runs queued before due dates were stored still carry the 30-day promise.
    let due_at = json_text(row, "due_at").or_else(|| {
        requested.map(|t| (t + chrono::Duration::days(DELETION_DUE_DAYS)).to_rfc3339())
    });
    let eta_seconds = match (run.status.as_str(), requested) {
        ("processing" | "running", Some(started)) => super::iters::eta_seconds_at_rate(
            (chrono::Utc::now() - started).num_seconds(),
            run.completed_steps + run.failed_steps,
            run.total_steps,
        ),
        _ => None,
    };
    Some(DeletionRunDetail {
        what,
        requested_by,
        reason: json_text(row, "reason"),
        ticket: json_text(row, "ticket"),
        due_at,
        cancelled_by,
        cancelled_at: json_text(row, "cancelled_at"),
        cancel_reason: json_text(row, "cancel_reason"),
        eta_seconds,
        run,
    })
}

#[cfg(feature = "ssr")]
async fn deletion_details(
    rows: Vec<serde_json::Value>,
    viewer: &valence::Valence,
) -> Vec<DeletionRunDetail> {
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        if let Some(detail) = deletion_detail_from_row(row, viewer).await {
            out.push(detail);
        }
    }
    out
}

#[cfg(feature = "ssr")]
fn summary_rows(
    groups: Vec<(String, String, u64, u64, u64)>,
    root_table: &str,
) -> Vec<DeletionSummaryRow> {
    groups
        .into_iter()
        .map(
            |(table, action, total, completed, failed)| DeletionSummaryRow {
                what_happens: deletion_what_happens(&table, &action, root_table),
                table,
                action,
                total,
                completed,
                failed,
            },
        )
        .collect()
}

fn validate_reason(reason: &str) -> Result<String, String> {
    let reason = reason.trim();
    if reason.is_empty() {
        return Err("Say why. The reason is shown on the run page.".to_string());
    }
    if reason.chars().count() > DELETION_REASON_MAX_CHARS {
        return Err(format!(
            "Keep the reason under {DELETION_REASON_MAX_CHARS} characters."
        ));
    }
    Ok(reason.to_string())
}

fn validate_ticket(ticket: Option<String>) -> Result<Option<String>, String> {
    let ticket = ticket
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
    match ticket {
        Some(t) if t.chars().count() > DELETION_TICKET_MAX_CHARS => Err(format!(
            "Keep the ticket under {DELETION_TICKET_MAX_CHARS} characters."
        )),
        other => Ok(other),
    }
}

#[uf_product_macros::server]
pub(crate) async fn list_deletion_runs_for_schema(
    schema_name: String,
) -> Result<Vec<DeletionRunDetail>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::deletion::DeletionService;

        validate_schema_name(&schema_name).map_err(super::helpers::validation_error)?;
        let Some(table) = resolve_schema_table_name(&schema_name) else {
            return Ok(Vec::new());
        };
        let v = super::helpers::viewer_valence().await?;
        let rows = DeletionService::list_runs_for_schema(table.as_str(), &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        Ok(deletion_details(rows, &v).await)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = schema_name;
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server]
pub async fn list_deletion_runs(limit: u32) -> Result<Vec<DeletionRunView>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::deletion::DeletionService;

        let v = super::helpers::viewer_valence().await?;
        let rows = DeletionService::list_runs_recent(clamp_deletion_list_limit(limit), &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        Ok(rows
            .into_iter()
            .filter_map(|row| deletion_run_view_from_value(&row))
            .collect())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = limit;
        unreachable!("Server functions require SSR feature")
    }
}

/// One page of the deletions list for a tab (`all`, `in_progress`, `failed`, `done`), searched
/// on person, record and reason through the request's quick search.
#[uf_product_macros::server]
pub async fn list_deletion_runs_page(
    request: PageRequest,
    tab: String,
) -> Result<Page<DeletionRunDetail>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::deletion::DeletionService;

        let v = super::helpers::viewer_valence().await?;
        let rows = DeletionService::list_runs_recent(DELETION_LIST_SCAN, &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        let rows: Vec<serde_json::Value> = rows
            .into_iter()
            .filter(|row| {
                let status = row.get("status").and_then(|s| s.as_str()).unwrap_or("");
                deletion_tab_matches(&tab, status)
            })
            .collect();
        let query = request.quick_search.clone().unwrap_or_default();
        let matching: Vec<DeletionRunDetail> = deletion_details(rows, &v)
            .await
            .into_iter()
            .filter(|d| deletion_matches_search(d, &query))
            .collect();
        let total = matching.len();
        let offset = request.offset as usize;
        let limit = request.limit.max(1) as usize;
        let items: Vec<DeletionRunDetail> = matching.into_iter().skip(offset).take(limit).collect();
        let has_more = offset + items.len() < total;
        Ok(Page {
            items,
            has_more,
            total_count: Some(total as u64),
            next_request_offset: has_more.then(|| (offset + limit) as u32),
            next_cursor: None,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (request, tab);
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server]
pub async fn get_deletion_run(run_id: String) -> Result<Option<DeletionRunDetail>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::deletion::DeletionService;

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let v = super::helpers::viewer_valence().await?;
        let row = DeletionService::get_run_json(&run_id, &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        match row {
            Some(row) => Ok(deletion_detail_from_row(&row, &v).await),
            None => Ok(None),
        }
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = run_id;
        unreachable!("Server functions require SSR feature")
    }
}

/// A run's steps. Record ids are cut to six characters for viewers without ValenceAdmin.
#[uf_product_macros::server]
pub async fn list_deletion_run_steps(
    run_id: String,
) -> Result<Vec<DeletionStepView>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::query::{QueryCore, SortDirection, StringPredicate};
        use valence_platform::ValenceDeletionStep;

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let v = super::helpers::viewer_valence().await?;
        let full_ids =
            uf_product::permissions::has_permission(valence_backend::VALENCE_ADMIN_PERMISSION)
                .await;
        let mut rows: Vec<ValenceDeletionStep> =
            QueryCore::new("valence_deletion_step".to_string())
                .where_string(
                    "run_id".to_string(),
                    StringPredicate::Equals(run_id.clone()),
                )
                .order_by("depth".to_string(), SortDirection::Desc)
                .limit(500)
                .execute(
                    &v,
                    valence::use_!(r#"In the **Valence ops console**, when an operator opens a **deletion run**, we **list its deletion steps** so the console can show which records were queued and their status. Authenticated operators see the step list on that page."#),
                )
                .await
                .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        rows.sort_by(|a, b| {
            let da = *a.depth();
            let db = *b.depth();
            db.cmp(&da).then_with(|| a.record_id().cmp(b.record_id()))
        });
        Ok(rows
            .into_iter()
            .filter_map(|s| {
                let step_id = s.id()?.id().to_string();
                let record_id = if full_ids {
                    s.record_id().clone()
                } else {
                    super::session::short_id(s.record_id())
                };
                Some(DeletionStepView {
                    step_id,
                    record_table: s.record_table().clone(),
                    record_id,
                    action: s.action().to_string(),
                    depth: *s.depth(),
                    status: s.status().to_string(),
                })
            })
            .collect())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = run_id;
        unreachable!("Server functions require SSR feature")
    }
}

/// "What gets removed": the run's steps grouped by table and action, in plan order.
#[uf_product_macros::server]
pub async fn get_deletion_run_summary(
    run_id: String,
) -> Result<Vec<DeletionSummaryRow>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::deletion::DeletionService;
        use valence_platform::deletion::run_service::DeletionService as RunService;

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let v = super::helpers::viewer_valence().await?;
        let root_table = DeletionService::get_run_json(&run_id, &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?
            .and_then(|row| json_text(&row, "root_table"))
            .unwrap_or_default();
        let groups = RunService::deletion_run_summary(&run_id, &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        Ok(summary_rows(
            groups
                .into_iter()
                .map(|g| {
                    (
                        g.table,
                        g.action.as_str().to_string(),
                        g.total,
                        g.completed,
                        g.failed,
                    )
                })
                .collect(),
            &root_table,
        ))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = run_id;
        unreachable!("Server functions require SSR feature")
    }
}

/// Why a failed run stopped; `None` for a run that hasn't failed.
#[uf_product_macros::server]
pub async fn get_deletion_run_failure(
    run_id: String,
) -> Result<Option<DeletionFailureView>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence_platform::deletion::run_service::DeletionService as RunService;

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let v = super::helpers::viewer_valence().await?;
        let failure = RunService::deletion_run_failure(&run_id, &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        Ok(failure.map(|f| {
            let kind = f.failure_kind.as_str().to_string();
            DeletionFailureView {
                next_step: deletion_failure_next_step(&kind).to_string(),
                table: f.table,
                kind,
                message: f.message,
            }
        }))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = run_id;
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server(permission = "ValenceAdmin")]
pub async fn cancel_deletion_run(
    run_id: String,
    reason: String,
) -> Result<DeletionCancelResult, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let ctx = higgs::Higgs::from_request().await?;
        require_session(&ctx)?;
        use valence_platform::deletion::run_service::DeletionService as RunService;

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let reason = validate_reason(&reason).map_err(super::helpers::validation_message)?;
        let v = ctx
            .valence()
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        let by = serde_json::to_value(v.actor()).unwrap_or(serde_json::Value::Null);
        let outcome = RunService::cancel_run(&run_id, by, Some(reason), &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        Ok(DeletionCancelResult {
            completed_steps: outcome.completed_steps,
            remaining_steps: outcome.remaining_steps,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (run_id, reason);
        unreachable!("Server functions require SSR feature")
    }
}

/// Run the failed steps of a failed run again. Returns how many steps were re-queued.
#[uf_product_macros::server(permission = "ValenceAdmin")]
pub async fn retry_deletion_steps(run_id: String) -> Result<u64, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let ctx = higgs::Higgs::from_request().await?;
        require_session(&ctx)?;
        use valence_platform::deletion::run_service::DeletionService as RunService;

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let v = ctx
            .valence()
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        let by = serde_json::to_value(v.actor()).unwrap_or(serde_json::Value::Null);
        RunService::retry_failed_steps(&run_id, by, &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = run_id;
        unreachable!("Server functions require SSR feature")
    }
}

/// What deleting a record would remove, grouped like the run page's "What gets removed".
///
/// Gated on ValenceAdmin: the deletion graph is read straight from the backends without read
/// policies, so its per-table counts (and whether the id exists) are only for the people who
/// can queue the deletion.
#[uf_product_macros::server(permission = "ValenceAdmin")]
pub async fn get_deletion_plan_preview(
    schema_name: String,
    entity_id: String,
) -> Result<DeletionPlanPreview, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::deletion::dag::{DeletionAction, DeletionDag};

        let ctx = higgs::Higgs::from_request().await?;
        require_session(&ctx)?;
        validate_schema_name(&schema_name).map_err(super::helpers::validation_error)?;
        validate_entity_id(&entity_id).map_err(super::helpers::validation_error)?;
        let v = ctx
            .valence()
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        let Some(table) = resolve_schema_table_name(&schema_name) else {
            return Err(super::helpers::not_found_error("Unknown schema"));
        };
        let bare = valence::deletion::normalize_record_id_for_deletion(
            &table,
            &normalize_entity_id_for_lookup(entity_id),
        );
        let dag = DeletionDag::compute(&table, &bare, &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        let mut nodes = dag.nodes;
        DeletionDag::sort_for_execution(&mut nodes);
        let mut groups: Vec<(String, String, u64, u64, u64)> = Vec::new();
        let mut records = 0u64;
        for node in &nodes {
            let action = match node.action {
                DeletionAction::CascadeDelete => {
                    records += 1;
                    "delete"
                }
                _ => "unrelate",
            };
            match groups
                .iter_mut()
                .find(|g| g.0 == node.table && g.1 == action)
            {
                Some(group) => group.2 += 1,
                None => groups.push((node.table.clone(), action.to_string(), 1, 0, 0)),
            }
        }
        let due_by = (chrono::Utc::now() + chrono::Duration::days(DELETION_DUE_DAYS)).to_rfc3339();
        Ok(DeletionPlanPreview {
            rows: summary_rows(groups, &table),
            records,
            due_by,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, entity_id);
        unreachable!("Server functions require SSR feature")
    }
}

/// Queue a record's deletion with a reason (and optional ticket). Returns the new run id.
///
/// Checks ValenceAdmin, not read access, so an admin can remove a record they can't read.
#[uf_product_macros::server(permission = "ValenceAdmin")]
pub async fn delete_entity_queue(
    schema_name: String,
    entity_id: String,
    reason: String,
    ticket: Option<String>,
) -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let ctx = higgs::Higgs::from_request().await?;
        require_session(&ctx)?;
        validate_schema_name(&schema_name).map_err(super::helpers::validation_error)?;
        validate_entity_id(&entity_id).map_err(super::helpers::validation_error)?;
        let reason = validate_reason(&reason).map_err(super::helpers::validation_message)?;
        let ticket = validate_ticket(ticket).map_err(super::helpers::validation_message)?;
        let v = ctx
            .valence()
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        let Some(table) = resolve_schema_table_name(&schema_name) else {
            return Err(super::helpers::not_found_error("Unknown schema"));
        };
        let eid = normalize_entity_id_for_lookup(entity_id);
        let run_id = valence::admin_entity_delete::queue_delete_entity_returning_run_id(
            table.as_str(),
            &eid,
            &v,
        )
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?
        .ok_or_else(|| {
            super::helpers::validation_message(
                "This record is already being deleted, or it's gone.",
            )
        })?;
        // The pinned valence has no queue-with-request call yet, so the request details go on
        // in a second write. If it fails, say plainly that the deletion is queued anyway.
        let due_at = chrono::Utc::now() + chrono::Duration::days(DELETION_DUE_DAYS);
        valence::deletion::DeletionService::merge_run(
            &run_id,
            serde_json::json!({ "reason": reason, "ticket": ticket, "due_at": due_at }),
            &v,
        )
        .await
        .map_err(|e| {
            super::helpers::io_error(format!(
                "The deletion is queued as run {run_id}, but its reason wasn't saved: {e}"
            ))
        })?;
        Ok(run_id)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, entity_id, reason, ticket);
        unreachable!("Server functions require SSR feature")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detail(status: &str) -> DeletionRunDetail {
        DeletionRunDetail {
            run: DeletionRunView {
                run_id: "r1".into(),
                root_table: "todo".into(),
                root_record_id: "td_01HV9Q2M7K".into(),
                status: status.into(),
                total_steps: 4,
                completed_steps: 1,
                failed_steps: 0,
                requested_at: "2026-11-01T10:00:00Z".into(),
            },
            what: "A todo: Pack the demo kit".into(),
            requested_by: "Ines Okoro".into(),
            reason: Some("Asked in Harbor Lane".into()),
            ticket: Some("HL-2302".into()),
            due_at: Some("2026-12-01T10:00:00Z".into()),
            cancelled_by: None,
            cancelled_at: None,
            cancel_reason: None,
            eta_seconds: None,
        }
    }

    #[test]
    fn status_words_match_the_design() {
        assert_eq!(deletion_status_label("queued"), "Waiting to start");
        assert_eq!(deletion_status_label("scanning"), "Waiting to start");
        assert_eq!(deletion_status_label("processing"), "Removing records");
        assert_eq!(deletion_status_label("completed"), "Done");
        assert_eq!(deletion_status_label("failed"), "Failed");
        assert_eq!(deletion_status_label("cancelled"), "Cancelled");
    }

    #[test]
    fn tabs_split_runs_by_status() {
        assert!(deletion_tab_matches("all", "cancelled"));
        assert!(deletion_tab_matches("in_progress", "queued"));
        assert!(deletion_tab_matches("in_progress", "processing"));
        assert!(!deletion_tab_matches("in_progress", "completed"));
        assert!(deletion_tab_matches("failed", "failed"));
        assert!(!deletion_tab_matches("failed", "cancelled"));
        assert!(deletion_tab_matches("done", "completed"));
        assert!(!deletion_tab_matches("done", "cancelled"));
    }

    #[test]
    fn search_covers_person_record_and_reason() {
        let d = detail("processing");
        assert!(deletion_matches_search(&d, ""));
        assert!(deletion_matches_search(&d, "ines"));
        assert!(deletion_matches_search(&d, "demo kit"));
        assert!(deletion_matches_search(&d, "td_01hv"));
        assert!(deletion_matches_search(&d, "harbor"));
        assert!(deletion_matches_search(&d, "hl-2302"));
        assert!(!deletion_matches_search(&d, "northwind"));
    }

    #[test]
    fn what_happens_names_root_children_and_links() {
        assert_eq!(deletion_what_happens("todo", "delete", "todo"), "Deleted");
        assert_eq!(
            deletion_what_happens("task", "delete", "todo"),
            "Deleted with it"
        );
        assert_eq!(
            deletion_what_happens("tag", "unrelate", "todo"),
            "Link removed; the tag records stay"
        );
    }

    #[test]
    fn labels_use_the_right_article_and_short_ids() {
        assert_eq!(deletion_titled_label("todo", "Pack"), "A todo: Pack");
        assert_eq!(deletion_titled_label("account", "Club"), "An account: Club");
        assert_eq!(
            deletion_fallback_label("todo", "td_01HV9Q2M7K"),
            "todo td_01H…"
        );
    }

    #[test]
    fn reasons_are_required_and_bounded() {
        assert!(validate_reason("   ").is_err());
        assert_eq!(
            validate_reason(" Asked for it ").as_deref(),
            Ok("Asked for it")
        );
        assert!(validate_reason(&"x".repeat(DELETION_REASON_MAX_CHARS + 1)).is_err());
        assert_eq!(validate_ticket(Some("  ".into())), Ok(None));
        assert!(validate_ticket(Some("x".repeat(DELETION_TICKET_MAX_CHARS + 1))).is_err());
    }
}
