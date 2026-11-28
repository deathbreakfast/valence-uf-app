//! Entity view, privacy evaluation, ownership, and delete-queue server functions.

use leptos::prelude::*;
use orbital_paging::{Page, PageRequest};
#[cfg(feature = "ssr")]
use std::collections::BTreeMap;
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
use super::privacy::build_entity_privacy_eval_card_data;
#[cfg(feature = "ssr")]
use super::registry::{
    build_owner_from_ownership, get_schema_metadata_by_name, resolve_schema_table_name,
    transfer_row_from_value,
};
use super::types::*;
use valence_backend::{
    DeletionRunView, DeletionStepView, IterBatchView, IterEntityEvaluation, IterInfo,
    IterRowErrorView, IterRunSummary, IterRunView, SchemaListItem, TraitListItem,
};

#[uf_product_macros::server]
pub async fn get_entity_privacy_evaluation(
    schema_name: String,
    entity_id: String,
) -> Result<EntityPrivacyEvalCardData, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::query::QueryCore;

        validate_schema_name(&schema_name).map_err(super::helpers::validation_error)?;
        let entity_id = normalize_entity_id_for_lookup(entity_id);
        validate_entity_id(&entity_id).map_err(super::helpers::validation_error)?;

        let registry = SchemaRegistry::global();
        let key = resolve_schema_table_name(&schema_name).ok_or_else(|| {
            super::helpers::not_found_error(format!("Schema not found: {schema_name}"))
        })?;
        let schema = registry.get_full_schema(key.as_str()).ok_or_else(|| {
            super::helpers::not_found_error(format!("Schema not found: {schema_name}"))
        })?;

        let viewer_valence = super::helpers::viewer_valence().await?;

        let entity = QueryCore::get_entity(
            schema.name.clone(),
            &entity_id,
            &viewer_valence,
            valence::use_!(r#"In the **Valence ops console**, when an operator opens the **privacy evaluation** panel for a record, we **load that entity** so the console can show which fields the current viewer may read. Authenticated operators on the console see the evaluation."#),
        )
            .await
            .map_err(|e| super::helpers::io_error(format!("Failed to query record: {e}")))?
            .ok_or_else(|| {
                super::helpers::not_found_error(format!(
                    "Record not found: {schema_name}/{entity_id}"
                ))
            })?;

        let record = serde_json::Value::Object(entity.data.into_iter().collect());
        let viewer_actor = viewer_valence.actor().clone();

        Ok(build_entity_privacy_eval_card_data(
            schema,
            &record,
            &viewer_actor,
        ))
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, entity_id);
        unreachable!("Server functions require SSR feature")
    }
}

/// Get an entity view (schema + record + related panels) by schema name + id.
///
/// Loads under **viewer Valence** with an authenticated session so the record's read
/// policy and field policies apply. A record the viewer may not read comes back as
/// [`EntityViewResult::Hidden`] with the denying policy and only the facts the viewer
/// may see; an unknown id or schema comes back as [`EntityViewResult::Missing`].
#[uf_product_macros::server]
pub async fn get_entity_view(
    schema_name: String,
    entity_id: String,
) -> Result<EntityViewResult, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::entity::EntityRead;
        use valence::query::QueryCore;

        validate_schema_name(&schema_name).map_err(super::helpers::validation_error)?;
        let entity_id = normalize_entity_id_for_lookup(entity_id);
        validate_entity_id(&entity_id).map_err(super::helpers::validation_error)?;

        let Some(schema) = get_schema_metadata_by_name(&schema_name) else {
            return Ok(EntityViewResult::Missing {
                schema: schema_name,
                id: entity_id,
            });
        };

        let registry = SchemaRegistry::global();
        let table_key = schema.name.clone();
        if registry.get_schema(&table_key).is_none() {
            return Err(super::helpers::not_found_error(format!(
                "Schema metadata not found: {schema_name}"
            )));
        }

        let viewer_v = super::helpers::viewer_valence().await?;

        let read = QueryCore::get_entity_read(
            table_key.as_str(),
            &entity_id,
            &viewer_v,
            valence::use_!(r#"**Show a record on its detail page.** In the Valence console, when someone opens a record's page, we load that record so the page can show its fields. Fields its read policy hides stay hidden, and a record the viewer can't read shows only that it exists and which policy denies it."#),
        )
        .await
        .map_err(|e| super::helpers::io_error(format!("Failed to query record: {e}")))?;

        let entity = match read {
            EntityRead::Missing => {
                return Ok(EntityViewResult::Missing {
                    schema: table_key,
                    id: entity_id,
                })
            }
            EntityRead::Hidden { policy } => {
                let policy = named_read_policy(&table_key, policy);
                let owner = load_owner(&table_key, &entity_id, &viewer_v).await;
                let deletions = load_deletions(&table_key, &entity_id, &viewer_v).await;
                return Ok(EntityViewResult::Hidden(EntityHiddenView {
                    schema: table_key,
                    created_at_ms: valence_backend::created_at_millis_from_id(&entity_id),
                    id: entity_id,
                    policy,
                    owner: owner.summary,
                    owner_path: owner.owner_entity_path,
                    deletions,
                }));
            }
            EntityRead::Found(entity) => entity,
        };

        let mut record = entity_record(&entity_id, &entity.data);
        record
            .lists
            .extend(load_many_to_many(&table_key, &entity_id, &viewer_v).await);
        let owner = load_owner(&table_key, &entity_id, &viewer_v).await;
        let deletions = load_deletions(&table_key, &entity_id, &viewer_v).await;
        let inverse_connections = load_inverse_connections(&schema, &entity_id, &viewer_v).await;

        Ok(EntityViewResult::Found(Box::new(EntityView {
            schema,
            record,
            owner,
            deletions,
            hidden_fields: entity.hidden_fields,
            inverse_connections,
            hidden_field_policies: entity.hidden_field_policies,
        })))
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, entity_id);
        unreachable!("Server functions require SSR feature")
    }
}

/// The policy to name when `policy` denied a read.
///
/// `default_deny` means no allow rule matched, so the schema's first read allow rule
/// (its own or a trait's) names what the viewer didn't satisfy.
#[cfg(feature = "ssr")]
fn named_read_policy(table_key: &str, policy: String) -> String {
    if policy != "default_deny" {
        return policy;
    }
    SchemaRegistry::global()
        .get_full_schema(table_key)
        .and_then(|full| {
            super::privacy::build_schema_privacy_card_data(&full)
                .rows
                .into_iter()
                .find(|row| row.action == "read" && row.bucket == "allow")
                .map(|row| row.policy.name)
        })
        .unwrap_or(policy)
}

/// Field values as display strings, with list values also kept one item per entry.
#[cfg(feature = "ssr")]
fn entity_record(entity_id: &str, data: &BTreeMap<String, serde_json::Value>) -> EntityRecord {
    let item_text = |item: &serde_json::Value| match item {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let mut values = BTreeMap::new();
    let mut lists = BTreeMap::new();
    for (key, value) in data {
        let text = match value {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Number(n) => n.to_string(),
            serde_json::Value::Bool(b) => b.to_string(),
            serde_json::Value::Null => "null".to_string(),
            serde_json::Value::Array(items) => {
                let items: Vec<String> = items.iter().map(item_text).collect();
                let joined = items.join(", ");
                lists.insert(key.clone(), items);
                joined
            }
            serde_json::Value::Object(_) => serde_json::to_string(value).unwrap_or_default(),
        };
        values.insert(key.clone(), text);
    }
    EntityRecord {
        id: entity_id.to_string(),
        values,
        lists,
    }
}

/// Related ids for each many-to-many connection, one `table:id` per linked record.
///
/// Edge rows hold only ids; opening a linked record applies that record's own read policy.
#[cfg(feature = "ssr")]
async fn load_many_to_many(
    table_key: &str,
    entity_id: &str,
    viewer_v: &valence::Valence,
) -> BTreeMap<String, Vec<String>> {
    let mut lists = BTreeMap::new();
    let Some(full) = SchemaRegistry::global().get_full_schema(table_key) else {
        return lists;
    };
    let from = valence::RecordId::new(table_key, entity_id);
    for conn in &full.connections {
        let Some(edge_table) = conn.edge_table.as_deref() else {
            continue;
        };
        let ids = viewer_v
            .get_many_to_many_target_record_ids(
                &from,
                edge_table,
                valence::use_!(r#"**List records this one links to.** In the Valence console, on a record's detail page, we read the ids on each many-to-many link so the Connections card can show one link per related record. Only ids are read, and opening one applies its own read policy."#),
            )
            .await
            .unwrap_or_default();
        let ids = ids
            .into_iter()
            .map(|rid| format!("{}:{}", rid.table(), rid.id()))
            .collect();
        lists.insert(conn.from_field.clone(), ids);
    }
    lists
}

#[cfg(feature = "ssr")]
async fn load_owner(
    table_key: &str,
    entity_id: &str,
    viewer_v: &valence::Valence,
) -> super::types::Owner {
    use valence::ownership::OwnershipService;

    let rid = valence::ownership::normalize_record_id_for_ownership(entity_id);
    let ownership_json = OwnershipService::get_ownership_json(table_key, &rid, viewer_v)
        .await
        .ok()
        .flatten();

    let Some(own) = ownership_json else {
        return super::types::Owner {
            id: String::new(),
            summary: None,
            is_viewer: false,
            owner_kind: "unknown".to_string(),
            ownership_status: String::new(),
            owner_entity_path: None,
            transfers: Vec::new(),
        };
    };
    let transfers = OwnershipService::transfer_history(table_key, &rid, viewer_v, 25)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(transfer_row_from_value)
        .collect::<Vec<_>>();
    build_owner_from_ownership(&own, transfers, viewer_v).await
}

#[cfg(feature = "ssr")]
async fn load_deletions(
    table_key: &str,
    entity_id: &str,
    viewer_v: &valence::Valence,
) -> Vec<DeletionRequest> {
    use valence::deletion::DeletionService;

    let rid = valence::ownership::normalize_record_id_for_ownership(entity_id);
    DeletionService::list_runs_for_record(table_key, &rid, viewer_v)
        .await
        .unwrap_or_default()
        .iter()
        .filter_map(deletion_request_from_row)
        .collect()
}

/// One Deletions-card row from a deletion run row. `requested_at` keeps the stored
/// text as is (no JSON quoting) so the card can render it as a Timestamp.
#[cfg(feature = "ssr")]
fn deletion_request_from_row(row: &serde_json::Value) -> Option<DeletionRequest> {
    let text = |key: &str| row.get(key).and_then(serde_json::Value::as_str);
    Some(DeletionRequest {
        id: text("id")?.to_string(),
        status: text("status").unwrap_or("unknown").to_string(),
        requested_at: text("requested_at").unwrap_or_default().to_string(),
    })
}

#[cfg(feature = "ssr")]
async fn load_inverse_connections(
    schema: &Schema,
    entity_id: &str,
    viewer_v: &valence::Valence,
) -> Vec<InverseConnectionData> {
    use valence::privacy::PrivacyEvaluator;
    use valence::query::{QueryCore, RecordPredicate, SortDirection};

    let registry = SchemaRegistry::global();
    let target_rid = valence::RecordId::new(schema.name.as_str(), entity_id);
    let mut results = Vec::new();

    for inv in &schema.inverse_connections {
        let query = QueryCore::new(inv.from_table.clone())
            .select(vec!["id".to_string()])
            .where_record(
                inv.from_field.clone(),
                RecordPredicate::Equals(target_rid.clone()),
            )
            .order_by("id".to_string(), SortDirection::Desc)
            .limit(10);

        let ids: Vec<valence::IdOnlyRecord> = query
            .execute(
                viewer_v,
                valence::use_!(r#"**List records that point here.** In the Valence console, on a record's detail page, we look up the ids of records in other schemas whose connections point at it, so the Connections card can link to each one. Only ids are listed, and opening one applies its own read policy."#),
            )
            .await
            .unwrap_or_default();

        let privacy_restricted = if let Some(ref_meta) = registry.get_schema(&inv.from_table) {
            PrivacyEvaluator::check_entity_read(
                ref_meta,
                &serde_json::Value::Object(serde_json::Map::new()),
                viewer_v,
            )
            .await
            .is_err()
        } else {
            false
        };

        results.push(InverseConnectionData {
            from_table: inv.from_table.clone(),
            from_field: inv.from_field.clone(),
            label: inv.label.clone(),
            referencing_ids: ids.into_iter().map(|r| r.id).collect(),
            privacy_restricted,
        });
    }

    results
}

/// Recent ownership transfers for a row (same source as the entity page transfer list).
#[uf_product_macros::server]
pub async fn get_entity_ownership_transfers(
    schema_name: String,
    entity_id: String,
) -> Result<Vec<OwnershipTransferRow>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use valence::ownership::OwnershipService;

        validate_schema_name(&schema_name).map_err(super::helpers::validation_error)?;
        let entity_id = normalize_entity_id_for_lookup(entity_id);
        validate_entity_id(&entity_id).map_err(super::helpers::validation_error)?;
        let Some(key) = resolve_schema_table_name(&schema_name) else {
            return Ok(Vec::new());
        };
        let viewer_v = super::helpers::viewer_valence().await?;
        let rid = valence::ownership::normalize_record_id_for_ownership(&entity_id);
        let rows = OwnershipService::transfer_history(key.as_str(), &rid, &viewer_v, 50)
            .await
            .map_err(|e| super::helpers::io_error(format!("Failed to load transfers: {e}")))?;
        Ok(rows
            .into_iter()
            .filter_map(transfer_row_from_value)
            .collect())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, entity_id);
        unreachable!("Server functions require SSR feature")
    }
}

#[uf_product_macros::server(permission = "ValenceAdmin")]
pub async fn delete_entity_queue(
    schema_name: String,
    entity_id: String,
) -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use higgs::Higgs;

        validate_schema_name(&schema_name).map_err(super::helpers::validation_error)?;
        validate_entity_id(&entity_id).map_err(super::helpers::validation_error)?;
        let ctx = Higgs::from_request().await?;
        require_session(&ctx)?;
        let v = ctx
            .valence()
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        let Some(table) = resolve_schema_table_name(&schema_name) else {
            return Err(super::helpers::not_found_error("Unknown schema"));
        };
        let eid = normalize_entity_id_for_lookup(entity_id);
        valence::admin_entity_delete::queue_delete_entity(table.as_str(), &eid, &v)
            .await
            .map_err(|e| super::helpers::io_error(format!("{e}")))?;
        Ok("Deletion queued".into())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, entity_id);
        unreachable!("Server functions require SSR feature")
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::deletion_request_from_row;
    use serde_json::json;

    #[test]
    fn requested_at_has_no_quotes_happy_path() {
        let row = json!({
            "id": "run_1",
            "status": "pending",
            "requested_at": "2026-05-02T20:58:02Z",
        });
        let request = deletion_request_from_row(&row).expect("row with an id");
        assert_eq!(request.requested_at, "2026-05-02T20:58:02Z");
        assert_eq!(request.status, "pending");
        assert_eq!(request.id, "run_1");
    }

    #[test]
    fn missing_requested_at_is_empty_sad() {
        let row = json!({ "id": "run_1", "requested_at": null });
        let request = deletion_request_from_row(&row).expect("row with an id");
        assert_eq!(request.requested_at, "");
        assert_eq!(request.status, "unknown");
    }

    #[test]
    fn row_without_id_is_skipped_sad() {
        assert!(deletion_request_from_row(&json!({ "status": "pending" })).is_none());
    }
}
