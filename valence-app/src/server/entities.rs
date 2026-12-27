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
    build_owner_from_ownership, get_schema_metadata_by_name, owner_summary_from_ownership,
    resolve_schema_table_name, transfer_row_from_value,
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

/// Get what the entity page shows for a schema name + id.
///
/// Reads under the **viewer's Valence** with [`QueryCore::get_entity_read`], so the page can
/// tell a record the viewer may not read ([`EntityViewResult::Hidden`], naming the policy)
/// from one that doesn't exist ([`EntityViewResult::Missing`]). Revealing that a record
/// exists is acceptable here: schema pages already list record ids to every signed-in
/// member. Fields the viewer can't read are left out and named in `hidden_field_policies`.
///
/// [`QueryCore::get_entity_read`]: valence::query::QueryCore::get_entity_read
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
            return Ok(EntityViewResult::Missing { schema_name });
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
            valence::use_!(r#"**Show a record on its detail page.** In the **Valence console**, when someone opens a record, we **load it under their own read policy** so the page shows the fields they may read. When the policy hides the whole record, the page says it exists and names that policy, since schema pages already list record ids."#),
        )
        .await
        .map_err(|e| super::helpers::io_error(format!("Failed to query record: {e}")))?;

        let rid = valence::ownership::normalize_record_id_for_ownership(&entity_id);
        let entity = match read {
            EntityRead::Missing => {
                return Ok(EntityViewResult::Missing {
                    schema_name: schema.name,
                })
            }
            EntityRead::Hidden { policy } => {
                use valence::ownership::OwnershipService;

                let ownership = OwnershipService::get_ownership_json(&table_key, &rid, &viewer_v)
                    .await
                    .ok()
                    .flatten();
                let owner = match &ownership {
                    Some(own) => owner_summary_from_ownership(own, &viewer_v).await,
                    None => None,
                };
                let created_at = ownership
                    .as_ref()
                    .and_then(|own| own.get("created_at"))
                    .and_then(valence_backend::rfc3339_from_json)
                    .or_else(|| {
                        valence_backend::created_at_from_id(&entity_id, chrono::Utc::now())
                    });
                return Ok(EntityViewResult::Hidden(HiddenRecord {
                    policy: entity_read_policy_name(policy, &table_key),
                    deletions: load_record_deletions(&table_key, &rid, &viewer_v).await,
                    schema_name: schema.name,
                    entity_id,
                    owner,
                    created_at,
                }));
            }
            EntityRead::Found(entity) => entity,
        };

        let record = EntityRecord {
            id: entity_id.clone(),
            values: entity
                .data
                .iter()
                .map(|(k, v)| (k.clone(), display_value(v)))
                .collect(),
            links: record_links(&table_key, &entity_id, &entity.data, &viewer_v).await,
        };

        let owner = {
            use valence::ownership::OwnershipService;

            let ownership_json = OwnershipService::get_ownership_json(&table_key, &rid, &viewer_v)
                .await
                .ok()
                .flatten();

            if let Some(ref own) = ownership_json {
                let transfers_raw =
                    OwnershipService::transfer_history(&table_key, &rid, &viewer_v, 25)
                        .await
                        .unwrap_or_default();
                let transfers = transfers_raw
                    .into_iter()
                    .filter_map(transfer_row_from_value)
                    .collect::<Vec<_>>();
                build_owner_from_ownership(own, transfers, &viewer_v).await
            } else {
                super::types::Owner {
                    id: "unknown".to_string(),
                    name: "Unknown".to_string(),
                    role: "—".to_string(),
                    email: None,
                    handle: "—".to_string(),
                    is_viewer: false,
                    owner_kind: "unknown".to_string(),
                    ownership_status: "—".to_string(),
                    owner_entity_path: None,
                    transfers: Vec::new(),
                }
            }
        };

        let deletions = load_record_deletions(&table_key, &rid, &viewer_v).await;
        let inverse_connections =
            load_inverse_connections(&schema, &table_key, &entity_id, &viewer_v).await;

        Ok(EntityViewResult::Found(Box::new(EntityView {
            schema,
            record,
            owner,
            deletions,
            hidden_fields: entity.hidden_fields,
            hidden_field_policies: entity.hidden_field_policies,
            inverse_connections,
        })))
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (schema_name, entity_id);
        unreachable!("Server functions require SSR feature")
    }
}

/// One stored value as page text. Strings keep no JSON quotes; arrays list their items.
#[cfg(feature = "ssr")]
fn display_value(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Array(arr) => {
            arr.iter().map(display_value).collect::<Vec<_>>().join(", ")
        }
        serde_json::Value::Object(_) => serde_json::to_string(v).unwrap_or_default(),
    }
}

/// Related record ids per connection field, one entry per related record: record-valued
/// fields from the row itself, many-to-many connections from their edge table.
///
/// Runs only after the viewer passed the record's read policy. The edge ids are ids only;
/// opening one applies that record's own read policy.
#[cfg(feature = "ssr")]
async fn record_links(
    table: &str,
    entity_id: &str,
    data: &BTreeMap<String, serde_json::Value>,
    viewer_v: &valence::Valence,
) -> BTreeMap<String, Vec<String>> {
    let mut links = BTreeMap::new();
    let Some(meta) = SchemaRegistry::global().get_schema(table) else {
        return links;
    };
    for conn in &meta.schema.connections {
        let ids: Vec<String> = if let Some(edge_table) = conn.edge_table.as_deref() {
            let from = valence::RecordId::new(table, entity_id);
            viewer_v
                .get_many_to_many_target_record_ids(
                    &from,
                    edge_table,
                    valence::use_!(r#"**Show a record on its detail page.** On a record's page in the **Valence console**, we **list the ids of the records it links to** through a many-to-many connection, so each related record shows as its own link. Opening one applies that record's read policy."#),
                )
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|r| format!("{}:{}", r.table(), r.id()))
                .collect()
        } else {
            match data.get(&conn.from_field) {
                Some(serde_json::Value::Array(items)) => items
                    .iter()
                    .map(display_value)
                    .filter(|s| !s.is_empty())
                    .collect(),
                Some(serde_json::Value::String(s)) if !s.is_empty() => vec![s.clone()],
                _ => Vec::new(),
            }
        };
        if !ids.is_empty() {
            links.insert(conn.from_field.clone(), ids);
        }
    }
    links
}

/// Name the policy that hid a record. Valence reports `default_deny` when no allow rule
/// matched; the page names the schema's (or its traits') first read allow rule instead,
/// since that is the rule the viewer didn't meet.
#[cfg(feature = "ssr")]
fn entity_read_policy_name(policy: String, table: &str) -> String {
    if policy != "default_deny" {
        return policy;
    }
    let Some(full) = SchemaRegistry::global().get_full_schema(table) else {
        return policy;
    };
    let own = full
        .policies
        .as_ref()
        .and_then(|p| p.read.as_ref())
        .and_then(|r| r.allow.first())
        .map(|r| r.name.clone());
    let from_trait = || {
        full.traits.iter().find_map(|t| {
            TraitRegistry::global()
                .get_definition(t)
                .and_then(|d| d.policies)
                .and_then(|p| p.read)
                .and_then(|r| r.allow.first())
                .map(|r| r.name.clone())
        })
    };
    own.or_else(from_trait).unwrap_or(policy)
}

/// One deletion run row as the Deletions card shows it. `requested_at` keeps no JSON
/// quotes, so the card's Timestamp can parse it.
#[cfg(feature = "ssr")]
fn deletion_request_from_row(row: &serde_json::Value) -> Option<DeletionRequest> {
    let id = row.get("id").and_then(|x| x.as_str())?.to_string();
    let status = row
        .get("status")
        .and_then(|x| x.as_str())
        .unwrap_or("unknown")
        .to_string();
    let requested_at = row
        .get("requested_at")
        .and_then(|x| {
            x.as_str()
                .map(str::to_string)
                .or_else(|| valence_backend::rfc3339_from_json(x))
        })
        .unwrap_or_default();
    Some(DeletionRequest {
        id,
        status,
        requested_at,
    })
}

#[cfg(feature = "ssr")]
async fn load_record_deletions(
    table: &str,
    rid: &str,
    viewer_v: &valence::Valence,
) -> Vec<DeletionRequest> {
    use valence::deletion::DeletionService;

    DeletionService::list_runs_for_record(table, rid, viewer_v)
        .await
        .unwrap_or_default()
        .iter()
        .filter_map(deletion_request_from_row)
        .collect()
}

#[cfg(feature = "ssr")]
async fn load_inverse_connections(
    schema: &Schema,
    table_key: &str,
    entity_id: &str,
    viewer_v: &valence::Valence,
) -> Vec<InverseConnectionData> {
    use valence::privacy::PrivacyEvaluator;
    use valence::query::{QueryCore, RecordPredicate, SortDirection};

    let registry = SchemaRegistry::global();
    let target_rid = valence::RecordId::new(table_key, entity_id);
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
                valence::use_!(r#"**List records that point here.** On a record's page in the **Valence console**, we **find records in other schemas whose connections point at it**, so the page can link to each one. Only their ids show here; opening one applies that record's read policy."#),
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

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn deletion_requested_at_has_no_quotes() {
        let row =
            json!({ "id": "run1", "status": "queued", "requested_at": "2026-05-02T20:58:02Z" });
        let d = deletion_request_from_row(&row).unwrap();
        assert_eq!(d.requested_at, "2026-05-02T20:58:02Z");
        assert!(!d.requested_at.contains('"'));
    }

    #[test]
    fn deletion_requested_at_millis_become_rfc3339() {
        let row =
            json!({ "id": "run1", "status": "queued", "requested_at": 1_714_298_400_000_i64 });
        assert_eq!(
            deletion_request_from_row(&row).unwrap().requested_at,
            "2024-04-28T10:00:00Z"
        );
    }

    #[test]
    fn deletion_row_without_id_is_skipped_sad() {
        assert_eq!(
            deletion_request_from_row(&json!({ "status": "queued" })),
            None
        );
        let d = deletion_request_from_row(&json!({ "id": "run2" })).unwrap();
        assert_eq!(d.requested_at, "");
        assert_eq!(d.status, "unknown");
    }

    #[test]
    fn display_value_keeps_no_quotes() {
        assert_eq!(display_value(&json!("open")), "open");
        assert_eq!(display_value(&json!(["tag:a", "tag:b"])), "tag:a, tag:b");
        assert_eq!(display_value(&json!(3)), "3");
    }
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
