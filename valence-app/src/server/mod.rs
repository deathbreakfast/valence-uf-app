//! Valence app server functions and DTOs.
//!
//! Host integrators should import server functions and DTOs from the [`valence_app`]
//! crate root. This module exposes the same **curated Ship surface** plus
//! `pub(crate)` helpers used by in-crate pages (dashboard platform cards, iter
//! dispatch, schema cards).
//!
//! This module backs the `/valence` UI with APIs for:
//! - schema and trait discovery from runtime registries,
//! - schema/entity detail payload assembly for pages,
//! - privacy card/evaluation payload generation,
//! - schema-or-id search and route redirection helpers,
//! - dashboard My Data and platform metric cards,
//! - storage size and cost for Your data and the Storage page, plus the cost settings.
//!
//! ## Security map
//!
//! - Every `#[server]` path requires an authenticated session before registry or
//!   Valence IO (viewer Valence for entity/field paths).
//! - Entity get/search/samples and owner contact use **viewer Valence** so schema
//!   field privacy applies (pages stay loadable; fields redact).
//! - Privacy evaluation binds to the **request actor only** (no client-supplied
//!   `viewer_id`).
//! - Mutating admin ops ([`valence_backend::VALENCE_ADMIN_SERVER_FNS`]) require
//!   session + `ValenceAdmin` via `#[uf_product_macros::server(permission = "...")]`.
//! - Detail hrefs use `valence_backend::valence_*_path` (percent-encoded segments);
//!   `validate_*` rejects blank, oversized, and path-unsafe ids.
//!
//! Schema list / iter / deletion pure contracts live in [`valence_backend`];
//! this module keeps Leptos `#[server]` wrappers and SSR-only registry IO.
//!
//! ## Errors
//!
//! Fallible ops return [`ServerFnError`](leptos::prelude::ServerFnError) (Leptos
//! boundary). Messages use stable class prefixes so operators can triage without
//! typed errors crossing the server-fn wire:
//!
//! - `auth:` — missing session or viewer Valence build failure
//! - `validation:` — blank, oversized, or path-unsafe ids ([`valence_backend::ValenceIdError`])
//! - `not_found:` — unknown schema, run, or entity after validation
//! - `permission:` — missing `ValenceAdmin` or Spectra query permission
//! - `io:` — Valence or registry IO failures
//! - `data_use_catalog_not_installed:` — the host never installed its data-use
//!   catalog at boot ([`DATA_USE_CATALOG_NOT_INSTALLED`])

mod dashboard;
mod data_uses;
mod deletions;
mod entities;
mod iters;
mod my_data;
mod schemas;
mod session;
mod storage;
mod traits;
mod types;

#[cfg(feature = "ssr")]
mod conversions;
#[cfg(feature = "ssr")]
mod data_use_rows;
#[cfg(feature = "ssr")]
mod helpers;
#[cfg(feature = "ssr")]
mod platform_admin;
#[cfg(feature = "ssr")]
mod privacy;
#[cfg(feature = "ssr")]
mod registry;
#[cfg(feature = "ssr")]
mod storage_settings;

// --- Ship surface (matches crate-root re-exports in `lib.rs`) -----------------

pub use dashboard::{get_dashboard_my_data_stats, DashboardMyDataStats};
pub use data_uses::{
    get_schema_data_uses, get_schema_personal_fields, get_trait_data_uses, get_unscoped_data_uses,
    DATA_USE_CATALOG_NOT_INSTALLED,
};
pub use deletions::{
    cancel_deletion_run, delete_entity_queue, get_deletion_plan_preview, get_deletion_run,
    get_deletion_run_failure, get_deletion_run_summary, list_deletion_run_steps,
    list_deletion_runs, list_deletion_runs_page, retry_deletion_steps, DeletionCancelResult,
    DeletionFailureView, DeletionPlanPreview, DeletionRunDetail, DeletionSummaryRow,
};
pub use entities::{
    get_entity_ownership_transfers, get_entity_privacy_evaluation, get_entity_view,
};
pub use iters::{
    cancel_iter_run, get_iter_run, get_schema_iters, host_can_run_iters, list_iter_run_batches,
    list_iter_run_errors, list_iter_runs, run_iter_on_entity, IterRunDetail,
};
pub use my_data::{download_my_data, get_my_data, MyData, MyDataRecord, MyDataSchema};
#[cfg(feature = "ssr")]
pub use platform_admin::register_valence_platform_admin;
pub use schemas::{
    get_schema, get_schema_privacy_policies, get_schema_samples, get_schemas, get_schemas_page,
    search_schema_or_id, SearchOutcome,
};
pub use session::viewer_is_valence_admin;
pub use storage::{get_my_storage, get_site_storage, get_storage_settings, save_storage_settings};
pub use traits::{get_trait, get_traits, get_traits_page};
pub use types::{
    DataUseReach, DataUseRow, EntityView, EntityViewResult, ForeignKeyRef, HiddenRecord,
    OwnerSummary, PersonalFieldRow, Schema, SchemaEdge, SchemaField, SchemaMeta, SchemaPrivacy,
    TraitDetail, TraitFieldInfo,
};
pub use valence_backend::storage::{
    CopiesSource, HistoryPoint, HistoryState, MeasureHow, MyStorageView, OwnerTotal, PriceState,
    SchemaRow, SiteStorage, SizeState, StorageSettings, StorageTotals, ValenceStorageView,
};
pub use valence_backend::{
    DeletionRunView, IterRunSummary, SchemaListItem, TraitListItem, VALENCE_ADMIN_PERMISSION,
};

// --- In-crate UI wiring (not part of the host integrator contract) ------------

pub(crate) use dashboard::{
    get_dashboard_active_deletions, get_dashboard_platform_error_offenders,
    get_dashboard_platform_headline, get_dashboard_platform_reads_breakdown,
    get_dashboard_platform_throughput, get_dashboard_platform_writes_breakdown,
    is_permission_error, DashboardChartPoint, DashboardChartSeries, DashboardErrorSlice,
    DashboardPlatformHeadline, DashboardStatCard,
};
pub(crate) use deletions::{
    deletion_run_is_active, deletion_status_label, list_deletion_runs_for_schema,
};
pub(crate) use iters::{
    evaluate_iter_for_entity, iter_rows_done, iter_run_is_active, list_recent_iter_runs_for_schema,
    start_iter_run,
};
pub(crate) use my_data::DownloadMyData;
pub(crate) use schemas::SearchSchemaOrId;
pub(crate) use schemas::MAX_SAMPLES;
pub(crate) use session::{provide_viewer_admin, short_id, use_viewer_admin};
pub(crate) use types::{
    DeletionRequest, EntityPrivacyEvalCardData, EntityRecord, InverseConnectionData,
    InverseSchemaConnection, Owner, OwnershipTransferRow, SampleRecord, SchemaConnection,
    SchemaPrivacyCardData,
};
pub(crate) use valence_backend::{
    DeletionStepView, IterBatchView, IterEntityEvaluation, IterInfo, IterRowErrorView, IterRunView,
    ITERS_PAGE_SIZE, SCHEMAS_PAGE_SIZE, TRAITS_PAGE_SIZE,
};

#[cfg(all(test, feature = "ssr"))]
mod ownership_row_parse_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::registry::transfer_row_from_value;
    use super::types::OwnershipTransferRow;

    #[test]
    fn transfer_row_parses_string_fields() {
        let t = transfer_row_from_value(serde_json::json!({
            "id": "t1",
            "from_owner_id": "a",
            "from_owner_type": "user",
            "to_owner_id": "b",
            "to_owner_type": "user",
            "transferred_at": "2024-01-02T00:00:00Z",
            "transferred_by": "alice",
            "reason": "handoff",
        }))
        .expect("parsed");
        assert_eq!(t.id, "t1");
        assert_eq!(t.reason.as_deref(), Some("handoff"));
    }

    #[test]
    fn transfer_row_numeric_timestamp_becomes_rfc3339() {
        let t = transfer_row_from_value(serde_json::json!({
            "id": "t2",
            "from_owner_id": "a",
            "from_owner_type": "user",
            "to_owner_id": "b",
            "to_owner_type": "account",
            "transferred_at": 42,
            "transferred_by": "sys",
        }))
        .unwrap();
        assert_eq!(t.transferred_at, "1970-01-01T00:00:42Z");
    }

    #[test]
    fn transfer_row_missing_id_returns_none() {
        assert!(transfer_row_from_value(serde_json::json!({ "from_owner_id": "x" })).is_none());
    }

    #[test]
    fn ownership_transfer_row_serde_defaults() {
        let json = r#"{"id":"x","from_owner_id":"a","from_owner_type":"user","to_owner_id":"b","to_owner_type":"user","transferred_at":"t","transferred_by":"u"}"#;
        let row: OwnershipTransferRow = serde_json::from_str(json).unwrap();
        assert!(row.reason.is_none());
    }
}
