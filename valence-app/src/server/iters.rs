//! Iter registration, run, and cancel server functions.

use leptos::prelude::*;
use orbital_paging::{Page, PageRequest};
#[cfg(feature = "ssr")]
use valence::SchemaRegistry;
#[cfg(feature = "ssr")]
use valence::TraitRegistry;
use valence_backend::{apply_schema_page_query, apply_trait_page_query};
#[cfg(feature = "ssr")]
use valence_backend::{
    clamp_deletion_list_limit, deletion_run_view_from_value, normalize_entity_id_for_lookup,
    schema_has_iter, validate_entity_id, validate_iter_name, validate_run_id, validate_schema_name,
    validate_trait_name,
};

#[cfg(feature = "ssr")]
use super::helpers::require_session;
#[cfg(feature = "ssr")]
use super::registry::{get_schema_metadata_by_name, resolve_table_for_schema};
use super::types::*;
use valence_backend::{
    DeletionRunView, DeletionStepView, IterBatchView, IterEntityEvaluation, IterInfo,
    IterRowErrorView, IterRunSummary, IterRunView, SchemaListItem, TraitListItem,
};

#[uf_product_macros::server]
pub async fn get_schema_iters(schema_name: String) -> Result<Vec<IterInfo>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::iter_descriptors_for_table;
        super::helpers::require_authenticated_session().await?;
        let table = resolve_table_for_schema(&schema_name)?;
        let descs = iter_descriptors_for_table(&table);
        Ok(descs
            .into_iter()
            .map(|d| IterInfo {
                name: d.iter_type_name.to_string(),
                description: String::new(),
                table_name: d.table_name.to_string(),
            })
            .collect())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = schema_name;
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server]
pub(crate) async fn list_recent_iter_runs_for_schema(
    schema_name: String,
    limit: u32,
) -> Result<Vec<IterRunSummary>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::SortDirection;
        use valence::StringPredicate;
        use valence_platform::ValenceIterRun;

        let table = resolve_table_for_schema(&schema_name)?;
        let v = super::helpers::viewer_valence().await?;
        let rows = ValenceIterRun::query(
            &v,
            valence::use_!(r#"In the **Valence operator UI**, we **load iter run records** for a schema so operators can see recent runs, open a detail page, or cancel work in flight. Only operators with access to that Valence console use these rows."#),
        )
        .where_target_table(StringPredicate::Equals(table))
        .order_by_created_at(SortDirection::Desc)
        .limit(limit)
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        Ok(rows
            .into_iter()
            .map(|run| IterRunSummary {
                run_id: run.id().map(|r| r.to_string()).unwrap_or_default(),
                iter_name: run.iter_name().clone(),
                target_table: run.target_table().clone(),
                status: run.status().to_string(),
                created_at: run.created_at().to_rfc3339(),
                total_rows: *run.total_rows(),
                processed_rows: *run.processed_rows(),
            })
            .collect())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, limit);
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server]
pub async fn list_iter_runs(
    offset: u32,
    limit: u32,
) -> Result<Page<IterRunSummary>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::SortDirection;
        use valence_platform::ValenceIterRun;

        let v = super::helpers::viewer_valence().await?;
        let mut rows = ValenceIterRun::query(
            &v,
            valence::use_!(r#"In the **Valence operator UI**, we **load iter run records** for a schema so operators can see recent runs, open a detail page, or cancel work in flight. Only operators with access to that Valence console use these rows."#),
        )
        .order_by_created_at(SortDirection::Desc)
        .offset(offset)
        .limit(limit + 1)
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?;

        let page = Page::from_oversized(
            rows.drain(..)
                .map(|run| IterRunSummary {
                    run_id: run.id().map(|r| r.to_string()).unwrap_or_default(),
                    iter_name: run.iter_name().clone(),
                    target_table: run.target_table().clone(),
                    status: run.status().to_string(),
                    created_at: run.created_at().to_rfc3339(),
                    total_rows: *run.total_rows(),
                    processed_rows: *run.processed_rows(),
                })
                .collect(),
            limit,
            if offset == 0 { Some(0) } else { None },
        );
        Ok(page)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (offset, limit);
        unreachable!("Server functions require SSR feature")
    }
}

/// Whether this host can start iters: Chronon must be wired for the iter orchestrator.
#[uf_product_macros::server]
pub async fn host_can_run_iters() -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        super::helpers::require_authenticated_session().await?;
        Ok(valence_platform::iter::dispatch::is_iter_chronon_registered())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!("Server functions require SSR feature")
    }
}

/// Message `start_iter_run` returns on a host without Chronon. No run row is written.
pub const ITERS_NEED_CHRONON: &str =
    "Iters can't start on this host: it doesn't run Chronon, which iters need to schedule their batches.";

#[uf_product_macros::server(permission = "ValenceAdmin")]
pub(crate) async fn start_iter_run(
    schema_name: String,
    iter_name: String,
) -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use higgs::Higgs;
        use valence_platform::iter::run_service::{IterRunOptions, IterService};

        validate_iter_name(&iter_name).map_err(super::helpers::validation_error)?;
        let ctx = Higgs::from_request().await?;
        require_session(&ctx)?;
        // Check the wiring before writing anything, so a refused start leaves no pending row.
        if !valence_platform::iter::dispatch::is_iter_chronon_registered() {
            return Err(super::helpers::validation_message(ITERS_NEED_CHRONON));
        }
        let v = ctx
            .valence()
            .map_err(|e| super::helpers::auth_error(e.to_string()))?;
        let table = resolve_table_for_schema(&schema_name)?;

        let schema = get_schema_metadata_by_name(&schema_name).ok_or_else(|| {
            super::helpers::not_found_error(format!("Schema not found: {schema_name}"))
        })?;
        if !schema_has_iter(&schema.iters, &iter_name) {
            return Err(super::helpers::validation_message(format!(
                "Iter {iter_name} not registered on schema {schema_name}"
            )));
        }

        let initiated_by =
            serde_json::to_string(v.actor()).unwrap_or_else(|_| "\"unknown\"".to_string());
        IterService::start(
            &v,
            &iter_name,
            &table,
            IterRunOptions::default().initiated_by(initiated_by),
        )
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, iter_name);
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server]
pub(crate) async fn evaluate_iter_for_entity(
    schema_name: String,
    entity_id: String,
) -> Result<Vec<IterEntityEvaluation>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::find_iter_descriptor;
        use valence::query::QueryCore;

        validate_entity_id(&entity_id).map_err(super::helpers::validation_error)?;
        let v = super::helpers::viewer_valence().await?;
        let table = resolve_table_for_schema(&schema_name)?;
        let entity_id = normalize_entity_id_for_lookup(entity_id);
        let row = QueryCore::get_record_json(
            table.clone(),
            &entity_id,
            &v,
            valence::use_!(r#"In the **Valence ops console**, when an operator **evaluates iters** for an entity, we **load that record as JSON** so each iter's should_run check can run against the row. Authenticated operators see the evaluation results on the console."#),
        )
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?
            .ok_or_else(|| super::helpers::not_found_error("Entity not found"))?;

        let schema = get_schema_metadata_by_name(&schema_name).ok_or_else(|| {
            super::helpers::not_found_error(format!("Schema not found: {schema_name}"))
        })?;

        let mut out = Vec::new();
        for iter_name in &schema.iters {
            let Some(desc) = find_iter_descriptor(&table, iter_name) else {
                continue;
            };
            match (desc.should_run)(v.clone(), row.clone()).await {
                Ok(ev) => out.push(IterEntityEvaluation {
                    iter_name: iter_name.clone(),
                    should_run: ev.should_run,
                    reason: ev.reason,
                }),
                Err(e) => out.push(IterEntityEvaluation {
                    iter_name: iter_name.clone(),
                    should_run: false,
                    reason: format!("should_run error: {}", e),
                }),
            }
        }
        Ok(out)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, entity_id);
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server(permission = "ValenceAdmin")]
pub async fn run_iter_on_entity(
    schema_name: String,
    entity_id: String,
    iter_name: String,
) -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use chrono::Utc;
        use higgs::Higgs;
        use valence::Model;
        use valence_platform::iter::row_worker::ValenceIterRowWorker;
        use valence_platform::iter::row_worker::ValenceIterRowWorkerParams;
        use valence_platform::{ValenceIterRun, ValenceIterRunStatus};

        validate_entity_id(&entity_id).map_err(super::helpers::validation_error)?;
        validate_iter_name(&iter_name).map_err(super::helpers::validation_error)?;
        let ctx = Higgs::from_request().await?;
        require_session(&ctx)?;
        let v_sys = ctx
            .valence()
            .map_err(|e| super::helpers::auth_error(e.to_string()))?;
        let table = resolve_table_for_schema(&schema_name)?;
        let entity_id = normalize_entity_id_for_lookup(entity_id);

        let schema = get_schema_metadata_by_name(&schema_name).ok_or_else(|| {
            super::helpers::not_found_error(format!("Schema not found: {schema_name}"))
        })?;
        if !schema_has_iter(&schema.iters, &iter_name) {
            return Err(super::helpers::validation_message(
                "Iter not registered on schema",
            ));
        }

        let viewer = ctx
            .valence()
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        let initiated_by =
            serde_json::to_string(viewer.actor()).unwrap_or_else(|_| "\"unknown\"".to_string());

        let run_id = uuid::Uuid::new_v4().to_string();
        let row = ValenceIterRun::new(
            iter_name.clone(),
            table.clone(),
            ValenceIterRunStatus::Pending,
            1,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            Utc::now(),
            initiated_by,
            Some(entity_id.clone()),
        )
        .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        ValenceIterRun::upsert(
            &run_id,
            row,
            &v_sys,
            valence::use_!(r#"From the **Valence operator UI**, we **create an iter run** (full schema or single entity) so background workers can walk rows. Operators who start the run use this record to track progress."#),
        )
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?;

        let batch_id = uuid::Uuid::new_v4().to_string();
        let actor_json = serde_json::to_value(viewer.actor())
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        ValenceIterRowWorker::send_with(
            actor_json,
            ValenceIterRowWorkerParams {
                run_id: run_id.clone(),
                batch_id,
                row_id: entity_id,
                iter_name,
                table_name: table,
            },
        )
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?;

        Ok(run_id)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, entity_id, iter_name);
        unreachable!("Server functions require SSR feature")
    }
}

/// Iter run detail plus who started it and the time left at the current rate.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IterRunDetail {
    /// The run's counters and status.
    pub run: IterRunView,
    /// Display name of whoever started the run.
    pub started_by: String,
    /// Seconds left at the current rate, while the run is active and has made progress.
    pub eta_seconds: Option<i64>,
}

/// Rows handled so far: changed, skipped and failed.
pub fn iter_rows_done(run: &IterRunView) -> i64 {
    run.processed_rows + run.skipped_rows + run.failed_rows
}

/// Whether a run status is still pending or processing (Cancel applies).
pub fn iter_run_is_active(status: &str) -> bool {
    matches!(status, "pending" | "scanning" | "processing")
}

/// Seconds left at the current rate: elapsed time scaled by the share of rows still to go.
pub fn eta_seconds_at_rate(elapsed_seconds: i64, done: i64, total: i64) -> Option<i64> {
    if done <= 0 || total <= done || elapsed_seconds <= 0 {
        return None;
    }
    Some(elapsed_seconds.saturating_mul(total - done) / done)
}

#[uf_product_macros::server]
pub async fn get_iter_run(run_id: String) -> Result<Option<IterRunDetail>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::Model;
        use valence_platform::ValenceIterRun;

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let v = super::helpers::viewer_valence().await?;
        let r = ValenceIterRun::get(
            &run_id,
            &v,
            valence::use_!(r#"In the **Valence operator UI**, we **load iter run records** for a schema so operators can see recent runs, open a detail page, or cancel work in flight. Only operators with access to that Valence console use these rows."#),
        )
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        let Some(run) = r else {
            return Ok(None);
        };
        let view = IterRunView {
            run_id: run_id.clone(),
            iter_name: run.iter_name().clone(),
            target_table: run.target_table().clone(),
            status: run.status().to_string(),
            total_rows: *run.total_rows(),
            scanned_rows: *run.scanned_rows(),
            processed_rows: *run.processed_rows(),
            skipped_rows: *run.skipped_rows(),
            failed_rows: *run.failed_rows(),
            created_at: run.created_at().to_rfc3339(),
            error_message: run.error_message().cloned(),
            target_row_id: run.target_row_id().cloned(),
        };
        let started_by = super::session::actor_display_name(
            &serde_json::Value::String(run.initiated_by().clone()),
            &v,
        )
        .await;
        let eta_seconds = if iter_run_is_active(&view.status) {
            let elapsed = (chrono::Utc::now() - *run.created_at()).num_seconds();
            eta_seconds_at_rate(elapsed, iter_rows_done(&view), view.total_rows)
        } else {
            None
        };
        Ok(Some(IterRunDetail {
            run: view,
            started_by,
            eta_seconds,
        }))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = run_id;
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server]
pub async fn list_iter_run_errors(
    run_id: String,
    offset: u32,
    limit: u32,
) -> Result<Page<IterRowErrorView>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::SortDirection;
        use valence::StringPredicate;
        use valence_platform::ValenceIterRowError;

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let v = super::helpers::viewer_valence().await?;
        let mut rows = ValenceIterRowError::query(
            &v,
            valence::use_!(r#"In the **Valence operator UI**, we **load iter run records** for a schema so operators can see recent runs, open a detail page, or cancel work in flight. Only operators with access to that Valence console use these rows."#),
        )
        .where_run_id(StringPredicate::Equals(run_id))
        .order_by_created_at(SortDirection::Desc)
        .offset(offset)
        .limit(limit + 1)
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?;

        let page = Page::from_oversized(
            rows.drain(..)
                .map(|e| IterRowErrorView {
                    id: e.id().map(|id| id.to_string()).unwrap_or_default(),
                    row_id: e.row_id().clone(),
                    error_kind: e.error_kind().to_string(),
                    error_message: e.error_message().clone(),
                    created_at: e.created_at().to_rfc3339(),
                })
                .collect(),
            limit,
            if offset == 0 { Some(0) } else { None },
        );
        Ok(page)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (run_id, offset, limit);
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server]
pub async fn list_iter_run_batches(
    run_id: String,
    offset: u32,
    limit: u32,
) -> Result<Page<IterBatchView>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::SortDirection;
        use valence::StringPredicate;
        use valence_platform::ValenceIterBatch;

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let v = super::helpers::viewer_valence().await?;
        let mut rows = ValenceIterBatch::query(
            &v,
            valence::use_!(r#"In the **Valence operator UI**, we **load iter run records** for a schema so operators can see recent runs, open a detail page, or cancel work in flight. Only operators with access to that Valence console use these rows."#),
        )
        .where_run_id(StringPredicate::Equals(run_id))
        .order_by_batch_index(SortDirection::Asc)
        .offset(offset)
        .limit(limit + 1)
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?;

        let page = Page::from_oversized(
            rows.drain(..)
                .map(|b| IterBatchView {
                    id: b.id().map(|id| id.to_string()).unwrap_or_default(),
                    batch_index: *b.batch_index(),
                    status: b.status().to_string(),
                    row_count: *b.row_count(),
                    processed: *b.processed(),
                    skipped: *b.skipped(),
                    failed: *b.failed(),
                })
                .collect(),
            limit,
            if offset == 0 { Some(0) } else { None },
        );
        Ok(page)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (run_id, offset, limit);
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server(permission = "ValenceAdmin")]
pub async fn cancel_iter_run(run_id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use higgs::Higgs;
        use valence_platform::{ValenceIterRunMutable, ValenceIterRunStatus};

        validate_run_id(&run_id).map_err(super::helpers::validation_error)?;
        let ctx = Higgs::from_request().await?;
        require_session(&ctx)?;
        let v = ctx
            .valence()
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        ValenceIterRunMutable::get(
            &run_id,
            &v,
            valence::use_!(r#"In **Valence operator iter runs**, we **load the iter run as a mutable builder** so it can be marked cancelled. Callers allowed for **Valence operator iter runs** use the updated data."#),
        )
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?
        .set_status(ValenceIterRunStatus::Cancelled)
        .map_err(|e| super::helpers::io_error(format!("{e}")))?
        .commit()
        .await
        .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = run_id;
        unreachable!("Server functions require SSR feature")
    }
}

#[cfg(test)]
mod run_math_tests {
    use super::{eta_seconds_at_rate, iter_run_is_active};

    #[test]
    fn eta_scales_elapsed_time_by_rows_left() {
        // 1,224 of 2,318 rows in 300 s leaves about 268 s.
        assert_eq!(eta_seconds_at_rate(300, 1224, 2318), Some(268));
    }

    #[test]
    fn eta_is_unknown_before_progress_and_after_the_end() {
        assert_eq!(eta_seconds_at_rate(300, 0, 10), None);
        assert_eq!(eta_seconds_at_rate(300, 10, 10), None);
        assert_eq!(eta_seconds_at_rate(0, 5, 10), None);
    }

    #[test]
    fn only_pending_and_processing_runs_are_active() {
        assert!(iter_run_is_active("pending"));
        assert!(iter_run_is_active("processing"));
        assert!(!iter_run_is_active("completed"));
        assert!(!iter_run_is_active("cancelled"));
    }
}
