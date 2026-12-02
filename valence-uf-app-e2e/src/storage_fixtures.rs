//! Harness-only storage scenarios for the Storage page specs.
//!
//! [`install_storage_spectra`] installs, once at startup, the process Spectra whose event
//! backend can be swapped. `POST /api/test/seed-storage {scenario, chronon, reset_settings}`
//! swaps in a fresh in-memory backend holding one scenario's daily storage rows and, with
//! `chronon: true`, installs a fake [`StorageRunHook`]. `get_site_storage` reads the global
//! Spectra router, so every later request sees the scenario. Each spec seeds its own
//! scenario, so lane order never matters.
//!
//! Scenarios: `measured` (two runs, the page must show only the newer one), `empty` (no
//! rows), `stale` (one run three days old), `estimated`, `failed` (two schemas failed) and
//! `no_copies_no_price` (replicas not visible).

use std::sync::{Arc, OnceLock, RwLock};

use async_trait::async_trait;
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use spectra::spectra_core::{
    EventAggregateResult, EventRow, EventStorageBackend, EventWriteRow, EventsAggregateFilter,
    EventsQueryFilter, PruneOutcome, StorageEngineType, StorageStats,
};
use spectra::{MemEventsBackend, MemMetricsBackend, Spectra};
use valence::{router_key, MEM_ENGINE_ID};
use valence_app::{
    set_storage_run_hook, StorageRunHook, VALENCE_STORAGE_OWNER_DAILY, VALENCE_STORAGE_SCHEMA_DAILY,
};

use crate::{e2e_router, e2e_system_valence};

/// Run id the fake Chronon hook returns.
pub const E2E_STORAGE_RUN_ID: &str = "e2e-storage-run";

/// Event backend that forwards to whichever in-memory backend the last seed installed.
struct SwapEvents(RwLock<Arc<MemEventsBackend>>);

impl SwapEvents {
    fn current(&self) -> Arc<MemEventsBackend> {
        Arc::clone(
            &self
                .0
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    fn swap(&self, next: Arc<MemEventsBackend>) {
        *self
            .0
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = next;
    }
}

#[async_trait]
impl EventStorageBackend for SwapEvents {
    fn engine_type(&self) -> StorageEngineType {
        self.current().engine_type()
    }

    async fn append_row(
        &self,
        table: &str,
        fields: &Value,
        ts: DateTime<Utc>,
        correlation_id: Option<&str>,
    ) -> spectra::Result<()> {
        self.current()
            .append_row(table, fields, ts, correlation_id)
            .await
    }

    async fn query_rows(&self, filter: EventsQueryFilter) -> spectra::Result<Vec<EventRow>> {
        self.current().query_rows(filter).await
    }

    async fn query_aggregate(
        &self,
        filter: EventsAggregateFilter,
    ) -> spectra::Result<EventAggregateResult> {
        self.current().query_aggregate(filter).await
    }

    async fn event_stats(&self, table: &str) -> spectra::Result<StorageStats> {
        self.current().event_stats(table).await
    }

    async fn prune_before(
        &self,
        table: &str,
        before: DateTime<Utc>,
        max_rows: u32,
    ) -> spectra::Result<PruneOutcome> {
        self.current().prune_before(table, before, max_rows).await
    }

    async fn append_rows_batch(&self, rows: &[EventWriteRow]) -> spectra::Result<()> {
        self.current().append_rows_batch(rows).await
    }
}

struct Installed {
    events: Arc<SwapEvents>,
    _spectra: Spectra,
}

static INSTALLED: OnceLock<Installed> = OnceLock::new();

/// Builds the process Spectra (and its global router) over a swappable, empty event backend.
///
/// # Errors
///
/// When Spectra fails to build.
pub fn install_storage_spectra() -> Result<(), String> {
    if INSTALLED.get().is_some() {
        return Ok(());
    }
    let events = Arc::new(SwapEvents(RwLock::new(Arc::new(MemEventsBackend::new()))));
    let spectra = Spectra::builder()
        .metrics_backend(Arc::new(MemMetricsBackend::new()))
        .events_backend(Arc::clone(&events) as Arc<dyn EventStorageBackend>)
        .build()
        .map_err(|e| e.to_string())?;
    let _ = INSTALLED.set(Installed {
        events,
        _spectra: spectra,
    });
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct SeedStorageRequest {
    pub scenario: String,
    /// Provide a fake Chronon run hook (Run now, Open in Chronon).
    #[serde(default)]
    pub chronon: bool,
    /// Delete the saved cost settings first.
    #[serde(default)]
    pub reset_settings: bool,
    /// Save this price per GB each month (USD) in the cost settings, after any reset.
    #[serde(default)]
    pub price_per_gb_month: Option<f64>,
}

/// One schema row in a run.
struct SchemaFixture {
    schema: &'static str,
    rows: i64,
    table_bytes: i64,
    index_bytes: i64,
    how: &'static str,
}

const fn fixture(
    schema: &'static str,
    rows: i64,
    table_bytes: i64,
    index_bytes: i64,
    how: &'static str,
) -> SchemaFixture {
    SchemaFixture {
        schema,
        rows,
        table_bytes,
        index_bytes,
        how,
    }
}

fn ds(at: DateTime<Utc>) -> String {
    at.format("%Y-%m-%d").to_string()
}

async fn write_run(
    events: &MemEventsBackend,
    at: DateTime<Utc>,
    run_id: &str,
    schemas: &[SchemaFixture],
    copies_reported: i64,
) -> Result<(), String> {
    let day = ds(at);
    for s in schemas {
        let avg = if s.rows > 0 {
            s.table_bytes / s.rows
        } else {
            -1
        };
        events
            .append_row(
                VALENCE_STORAGE_SCHEMA_DAILY,
                &json!({
                    "ds": day, "measured_at": at.to_rfc3339(), "run_id": run_id,
                    "schema": s.schema, "backend": "postgres", "rows": s.rows,
                    "table_bytes": s.table_bytes, "index_bytes": s.index_bytes,
                    "how": s.how, "avg_row_bytes": avg, "copies_reported": -1,
                }),
                at,
                None,
            )
            .await
            .map_err(|e| e.to_string())?;
    }
    let ok: Vec<&SchemaFixture> = schemas.iter().filter(|s| s.how != "failed").collect();
    events
        .append_row(
            VALENCE_STORAGE_SCHEMA_DAILY,
            &json!({
                "ds": day, "measured_at": at.to_rfc3339(), "run_id": run_id,
                "schema": "*", "backend": "postgres",
                "rows": ok.iter().map(|s| s.rows).sum::<i64>(),
                "table_bytes": ok.iter().map(|s| s.table_bytes).sum::<i64>(),
                "index_bytes": ok.iter().map(|s| s.index_bytes).sum::<i64>(),
                "how": "measured", "avg_row_bytes": -1, "copies_reported": copies_reported,
            }),
            at,
            None,
        )
        .await
        .map_err(|e| e.to_string())?;
    for (owner_id, rows, est_bytes) in [
        ("admin", 18_402_i64, 44_000_000_i64),
        ("outsider", 30, 84_200),
    ] {
        for schema in ["notification", "*"] {
            events
                .append_row(
                    VALENCE_STORAGE_OWNER_DAILY,
                    &json!({
                        "ds": day, "measured_at": at.to_rfc3339(), "run_id": run_id,
                        "owner_kind": "user", "owner_id": owner_id, "schema": schema,
                        "rows": rows, "est_bytes": est_bytes,
                    }),
                    at,
                    None,
                )
                .await
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn latest_schemas(how: &'static str) -> Vec<SchemaFixture> {
    vec![
        fixture("notification", 812_400, 1_380_000_000, 520_000_000, how),
        fixture("todo", 241_900, 690_000_000, 210_000_000, how),
        fixture("tag", 58_300, 61_000_000, 38_000_000, how),
    ]
}

async fn seed_events(scenario: &str, events: &MemEventsBackend) -> Result<(), String> {
    let now = Utc::now();
    let latest = now - Duration::hours(2);
    match scenario {
        "empty" => Ok(()),
        "measured" => {
            // An older, smaller run: the page must show only the newer one.
            let older = vec![
                fixture(
                    "notification",
                    700_000,
                    1_000_000_000,
                    400_000_000,
                    "measured",
                ),
                fixture("todo", 200_000, 500_000_000, 150_000_000, "measured"),
            ];
            write_run(events, latest - Duration::days(1), "run-older", &older, 2).await?;
            write_run(events, latest, "run-latest", &latest_schemas("measured"), 2).await
        }
        "stale" => {
            write_run(
                events,
                now - Duration::days(3),
                "run-stale",
                &latest_schemas("measured"),
                2,
            )
            .await
        }
        "estimated" => {
            write_run(
                events,
                latest,
                "run-estimated",
                &latest_schemas("estimated"),
                1,
            )
            .await
        }
        "failed" => {
            let mut schemas = latest_schemas("measured");
            schemas.push(fixture("account_membership", 4_120, -1, -1, "failed"));
            schemas.push(fixture("user_counter", 3_980, -1, -1, "failed"));
            write_run(events, latest, "run-failed", &schemas, 2).await
        }
        "no_copies_no_price" => {
            write_run(
                events,
                latest,
                "run-no-copies",
                &latest_schemas("measured"),
                -1,
            )
            .await
        }
        other => Err(format!("unknown storage scenario {other}")),
    }
}

/// Deletes the saved cost settings row straight from the harness backend.
async fn reset_settings() -> Result<(), String> {
    let key = router_key(gauge::embedded_surreal::LOGICAL_NAME, MEM_ENGINE_ID);
    let backend = e2e_router().resolve(&key).map_err(|e| e.to_string())?;
    match backend
        .delete_record("valence_storage_settings", "site")
        .await
    {
        Ok(()) => Ok(()),
        // Nothing saved yet.
        Err(e) if e.to_string().to_lowercase().contains("not found") => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

/// Writes the cost settings row straight to the harness backend, so Your data shows a cost.
async fn write_price(price_per_gb_month: f64) -> Result<(), String> {
    let table = "valence_storage_settings";
    e2e_system_valence()
        .backend_for_table(table)
        .map_err(|e| e.to_string())?
        .upsert_record(
            table,
            "site",
            json!({
                "id": "site",
                "price_per_gb_month": price_per_gb_month,
                "currency": "USD",
                "updated_at": Utc::now().to_rfc3339(),
            }),
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn seed_storage(
    Json(body): Json<SeedStorageRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let fail = |e: String| (StatusCode::INTERNAL_SERVER_ERROR, e);
    let installed = INSTALLED
        .get()
        .ok_or_else(|| fail("storage Spectra not installed".to_string()))?;
    if body.reset_settings {
        reset_settings().await.map_err(fail)?;
    }
    if let Some(price) = body.price_per_gb_month {
        write_price(price).await.map_err(fail)?;
    }
    let events = Arc::new(MemEventsBackend::new());
    seed_events(&body.scenario, &events)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    installed.events.swap(events);
    set_storage_run_hook(body.chronon.then(|| {
        StorageRunHook::new("/chronon/jobs/valence.storage-daily", || async {
            Ok(E2E_STORAGE_RUN_ID.to_string())
        })
    }));
    Ok(Json(json!({ "ok": true, "scenario": body.scenario })))
}
