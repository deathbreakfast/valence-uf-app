//! `ValenceAdmin` permission contract backing `valence-app` server macros.
//!
//! Browse/read endpoints (schema/trait registry, entity view, privacy eval,
//! iter/deletion run detail) stay open under viewer Valence (VU-01). Only
//! mutating admin ops listed here require `ValenceAdmin` + session, plus the
//! site-wide reads in [`VALENCE_ADMIN_READ_SERVER_FNS`].

/// Gauge permission name synced with `valence-app`'s `ValencePermission` manifest.
pub const VALENCE_ADMIN_PERMISSION: &str = "ValenceAdmin";

/// Server function names that must carry
/// `#[uf_product_macros::server(permission = "ValenceAdmin")]`.
pub const VALENCE_ADMIN_SERVER_FNS: &[&str] = &[
    "start_iter_run",
    "run_iter_on_entity",
    "cancel_iter_run",
    "delete_entity_queue",
    "cancel_deletion_run",
    "save_storage_settings",
    "retry_deletion_steps",
];

/// Read-only server function names that also require `ValenceAdmin`.
///
/// They carry `#[uf_product_macros::server(permission = "ValenceAdmin")]` because they show
/// more than the viewer's own data: the whole site (every schema's size and the biggest
/// owners), or a record's deletion graph, which is read without read policies.
pub const VALENCE_ADMIN_READ_SERVER_FNS: &[&str] =
    &["get_site_storage", "get_deletion_plan_preview"];

/// Returns whether `name` is a Valence mutating admin server function.
pub fn is_valence_admin_server_fn(name: &str) -> bool {
    VALENCE_ADMIN_SERVER_FNS.iter().any(|n| *n == name.trim())
}
