//! Schema discovery, samples, and schema-or-id search server functions.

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
use super::privacy::build_schema_privacy_card_data;
#[cfg(feature = "ssr")]
use super::registry::{get_schema_metadata_by_name, resolve_schema_table_name};
use super::types::*;
use valence_backend::{
    DeletionRunView, DeletionStepView, IterBatchView, IterEntityEvaluation, IterInfo,
    IterRowErrorView, IterRunSummary, IterRunView, SchemaListItem, TraitListItem,
};

/// Get all schemas (returns simplified list items for the index page)
/// Uses lightweight metadata only - no full schema parsing required
#[uf_product_macros::server]
pub async fn get_schemas() -> Result<Vec<SchemaListItem>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        super::helpers::require_authenticated_session().await?;
        let registry = SchemaRegistry::global();
        let schema_names = registry.list_schemas();

        let mut schemas = Vec::new();
        for name in schema_names {
            if let Some(metadata) = registry.get_schema(name) {
                schemas.push(SchemaListItem {
                    name: metadata.table_name.to_string(),
                    databases: metadata.databases.to_vec(),
                    version: metadata.version.to_string(),
                    description: metadata.description.map(str::to_string),
                });
            }
        }
        Ok(schemas)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!("Server functions require SSR feature")
    }
}

/// Paginated schemas endpoint.
///
/// Returns a [`Page<SchemaListItem>`] using the standard `orbital-paging`
/// over-fetch pattern. Schemas come from the in-memory registry so we
/// fetch all, sort, then slice. Quick search and structured filters from
/// [`PageRequest`] are applied server-side before pagination.
#[uf_product_macros::server]
pub async fn get_schemas_page(request: PageRequest) -> Result<Page<SchemaListItem>, ServerFnError> {
    let mut all = get_schemas().await?;
    all.sort_by(|a, b| a.name.cmp(&b.name));
    apply_schema_page_query(&mut all, &request);

    let total_count: Option<u64> = if request.is_first_page() {
        Some(all.len() as u64)
    } else {
        None
    };

    let sliced: Vec<SchemaListItem> = all
        .into_iter()
        .skip(request.offset as usize)
        .take((request.limit + 1) as usize)
        .collect();

    Ok(Page::from_oversized(sliced, request.limit, total_count))
}

/// Get a single schema by name
#[uf_product_macros::server]
pub async fn get_schema(schema_name: String) -> Result<Option<Schema>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        super::helpers::require_authenticated_session().await?;
        validate_schema_name(&schema_name).map_err(super::helpers::validation_error)?;
        Ok(get_schema_metadata_by_name(&schema_name))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = schema_name;
        unreachable!("Server functions require SSR feature")
    }
}

/// Return live schema privacy policies from the process [`SchemaRegistry`].
#[uf_product_macros::server]
pub async fn get_schema_privacy_policies(
    schema_name: String,
) -> Result<SchemaPrivacyCardData, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        super::helpers::require_authenticated_session().await?;
        let registry = SchemaRegistry::global();
        let key = resolve_schema_table_name(&schema_name).ok_or_else(|| {
            super::helpers::not_found_error(format!("Schema not found: {schema_name}"))
        })?;
        let schema = registry.get_full_schema(key.as_str()).ok_or_else(|| {
            super::helpers::not_found_error(format!("Schema not found: {schema_name}"))
        })?;

        Ok(build_schema_privacy_card_data(schema))
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = schema_name;
        unreachable!("Server functions require SSR feature")
    }
}

/// Get entity privacy evaluation for the **request actor only**.
///
/// Record load and evaluation both use viewer Valence; clients cannot supply a

/// Most ids the Newest records card shows. Each id costs one ownership read for its
/// created time, so the server caps what a client may ask for.
pub(crate) const MAX_SAMPLES: u32 = 50;

/// A requested sample count capped at [`MAX_SAMPLES`] plus the one extra id the card
/// fetches to know whether to offer Show 5 more.
pub(crate) fn clamp_sample_limit(limit: u32) -> u32 {
    limit.min(MAX_SAMPLES + 1)
}

#[uf_product_macros::server]
pub async fn get_schema_samples(
    schema_name: String,
    limit: u32,
) -> Result<Vec<SampleRecord>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::query::QueryCore;

        super::helpers::require_authenticated_session().await?;
        let limit = clamp_sample_limit(limit);
        let registry = SchemaRegistry::global();
        let Some(key) = resolve_schema_table_name(&schema_name) else {
            return Ok(Vec::new());
        };
        let table_name = if let Some(metadata) = registry.get_schema(key.as_str()) {
            metadata.table_name
        } else {
            return Ok(Vec::new());
        };

        let v = super::helpers::viewer_valence().await?;

        if table_name == "counter" {
            let mut samples: Vec<SampleRecord> = QueryCore::latest_ids(
                "counter",
                limit,
                &v,
                valence::use_!(r#"In the **Valence ops console** **schema browser**, we **list recent record ids** for the counter table so operators can sample what exists. Authenticated operators see the sample list on the schema page."#),
            )
                .await
                .map_err(|e| {
                    super::helpers::io_error(format!("Failed to query counter samples: {e}"))
                })?
                .into_iter()
                .map(|r| SampleRecord { id: r.id, created_at: None })
                .collect();
            if samples.is_empty()
                && QueryCore::get_entity(
                    "counter",
                    "singleton",
                    &v,
                    valence::use_!(r#"In the **Valence ops console** **schema browser**, when the counter table has no recent ids, we **load the singleton counter row** as a fallback sample so operators still see that the table has data. Authenticated operators see that sample on the schema page."#),
                )
                    .await
                    .map_err(|e| super::helpers::io_error(format!("Counter sample fallback: {e}")))?
                    .is_some()
            {
                samples.push(SampleRecord {
                    id: "singleton".into(),
                    created_at: None,
                });
            }
            return Ok(samples);
        }

        let ids = QueryCore::latest_ids(
            table_name,
            limit,
            &v,
            valence::use_!(r#"In the **Valence ops console** **schema browser**, we **list recent record ids** for a schema so operators can sample what exists in that table. Authenticated operators see the sample list on the schema page."#),
        )
            .await
            .map_err(|e| super::helpers::io_error(format!("Failed to query samples: {e}")))?;

        let mut samples = Vec::with_capacity(ids.len());
        for id_record in ids {
            let created_at = sample_created_at(table_name, &id_record.id, &v).await;
            samples.push(SampleRecord {
                id: id_record.id,
                created_at,
            });
        }

        Ok(samples)
    }

    #[cfg(not(feature = "ssr"))]
    {
        Ok(Vec::new())
    }
}

/// Created time for a sample id: the ownership row's `created_at` when the viewer can read
/// it, else the time in a ULID-style id. Only the id and that time show.
#[cfg(feature = "ssr")]
async fn sample_created_at(table: &str, id: &str, viewer: &valence::Valence) -> Option<String> {
    use valence::ownership::OwnershipService;

    let rid = valence::ownership::normalize_record_id_for_ownership(id);
    OwnershipService::get_ownership_json(table, &rid, viewer)
        .await
        .ok()
        .flatten()
        .and_then(|own| {
            own.get("created_at")
                .and_then(valence_backend::rfc3339_from_json)
        })
        .or_else(|| valence_backend::created_at_from_id(id, chrono::Utc::now()))
}

/// Where a dashboard search lands.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SearchOutcome {
    /// Open this path: a schema page or a readable record.
    Redirect(String),
    /// No schema has that name and no record has that id.
    NoMatch,
    /// The record exists but the viewer can't read it; the entity page shows its
    /// hidden state.
    Hidden(String),
}

/// Resolves a dashboard search token to a schema page, a record, or no match.
///
/// Matches a schema name (case-insensitive), then `schema:id`, then a bare id across
/// every schema, all under the viewer's session.
#[uf_product_macros::server]
#[server(SearchSchemaOrId)]
pub async fn search_schema_or_id(query: String) -> Result<SearchOutcome, ServerFnError> {
    use valence::query::QueryCore;

    let query = query.trim();

    if query.is_empty() {
        return Ok(SearchOutcome::NoMatch);
    }

    super::helpers::require_authenticated_session().await?;

    let registry = SchemaRegistry::global();

    // Check if it's an exact schema name match (case-insensitive)
    let schema_names = registry.list_schemas();
    for schema_name in &schema_names {
        if schema_name.eq_ignore_ascii_case(query) {
            return Ok(SearchOutcome::Redirect(
                valence_backend::valence_schema_path(schema_name),
            ));
        }
    }

    // Check if input contains ':' (schema:id format)
    if let Some(colon_pos) = query.find(':') {
        let schema_input = &query[..colon_pos];
        let entity_id = &query[colon_pos + 1..];

        if let Some(ui_schema) = get_schema_metadata_by_name(schema_input) {
            let table_key = ui_schema.name.as_str();
            let v = super::helpers::viewer_valence().await?;
            let path = valence_backend::valence_entity_path(table_key, entity_id);

            if let Ok(Some(_record)) = QueryCore::get_entity(
                table_key,
                entity_id,
                &v,
                valence::use_!(r#"**Look up an id from search.** In the **Valence ops console**, when an operator **searches** with a schema:id, we **load that entity** to confirm it exists before redirecting to its detail page. Authenticated operators use this to jump to the record."#),
            )
            .await
            {
                return Ok(SearchOutcome::Redirect(path));
            }
            if let Ok(Some(_id)) = QueryCore::get_id_only(
                table_key,
                entity_id,
                &v,
                valence::use_!(r#"**Look up an id from search.** In the **Valence ops console**, when an operator **searches** with a schema:id they can't read, we **check that the id exists** so the console opens the record's hidden state instead of saying nothing matched. Authenticated operators see only that the record exists."#),
            )
            .await
            {
                return Ok(SearchOutcome::Hidden(path));
            }
        }
    } else {
        // No colon - search across all schemas for the ID (viewer-scoped).
        let v = super::helpers::viewer_valence().await?;

        for schema_name in schema_names.iter().copied() {
            if let Ok(Some(_record)) = QueryCore::get_entity(
                schema_name,
                query,
                &v,
                valence::use_!(r#"**Look up an id from search.** In the **Valence ops console**, when an operator **searches** by id alone, we **look up that id across schemas** to find a matching entity and redirect to its detail page. Authenticated operators use this to jump to the record."#),
            )
            .await
            {
                return Ok(SearchOutcome::Redirect(valence_backend::valence_entity_path(
                    schema_name,
                    query,
                )));
            }
        }
        for schema_name in schema_names.iter().copied() {
            if let Ok(Some(_id)) = QueryCore::get_id_only(
                schema_name,
                query,
                &v,
                valence::use_!(r#"**Look up an id from search.** In the **Valence ops console**, when an operator **searches** by an id they can't read, we **check which schema holds that id** so the console opens the record's hidden state instead of saying nothing matched. Authenticated operators see only that the record exists."#),
            )
            .await
            {
                return Ok(SearchOutcome::Hidden(valence_backend::valence_entity_path(
                    schema_name,
                    query,
                )));
            }
        }
    }

    Ok(SearchOutcome::NoMatch)
}

// --- Valence Iter (Milestone 12) -------------------------------------------------

#[cfg(test)]
mod sample_limit_tests {
    use super::{clamp_sample_limit, MAX_SAMPLES};

    #[test]
    fn small_limits_pass_through() {
        assert_eq!(clamp_sample_limit(6), 6);
        assert_eq!(clamp_sample_limit(MAX_SAMPLES + 1), MAX_SAMPLES + 1);
    }

    #[test]
    fn huge_limits_are_capped_sad() {
        assert_eq!(clamp_sample_limit(u32::MAX), MAX_SAMPLES + 1);
    }
}
