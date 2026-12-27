//! Schema registry / ownership helpers used by entity and schema server fns (SSR).

use super::privacy::compute_inverse_connections;
use super::types::*;
use leptos::prelude::ServerFnError;
use valence::SchemaRegistry;
use valence::TraitRegistry;
use valence_backend::validate_schema_name;

pub(crate) fn annotate_trait_sources(schema: &mut Schema) {
    use std::collections::HashSet;

    let trait_reg = TraitRegistry::global();
    for trait_name in schema.traits.clone() {
        if let Some(def) = trait_reg.get_definition(&trait_name) {
            let existing_field_names: HashSet<String> =
                schema.fields.iter().map(|f| f.name.clone()).collect();
            let existing_conn_names: HashSet<String> =
                schema.connections.iter().map(|c| c.name.clone()).collect();

            for field in &mut schema.fields {
                if def.fields.iter().any(|tf| tf.name == field.name) && field.trait_source.is_none()
                {
                    field.trait_source = Some(trait_name.clone());
                }
            }

            for tf in def.fields {
                if existing_field_names.contains(tf.name) {
                    continue;
                }
                let fk = extract_record_table(tf.field_type).map(|ref_table| ForeignKeyRef {
                    ref_table: ref_table.to_string(),
                    field: "id".to_string(),
                });
                schema.fields.push(SchemaField {
                    name: tf.name.to_string(),
                    field_type: tf.field_type.to_string(),
                    primary: false,
                    nullable: !tf.required,
                    indexed: false,
                    unique: false,
                    default: None,
                    fk,
                    trait_source: Some(trait_name.clone()),
                });
            }

            for conn in &mut schema.connections {
                if def.connection_names.contains(&conn.name.as_str()) && conn.trait_source.is_none()
                {
                    conn.trait_source = Some(trait_name.clone());
                }
            }

            for &conn_name in def.connection_names {
                if existing_conn_names.contains(conn_name) {
                    continue;
                }
                if let Some(tf) = def.fields.iter().find(|f| f.name == conn_name) {
                    if let Some(ref_table) = extract_record_table(tf.field_type) {
                        let label = conn_name
                            .split('_')
                            .map(|w| {
                                let mut c = w.chars();
                                match c.next() {
                                    Some(first) => {
                                        first.to_uppercase().collect::<String>() + c.as_str()
                                    }
                                    None => String::new(),
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(" ");
                        schema.connections.push(SchemaConnection {
                            name: conn_name.to_string(),
                            from_table: schema.name.clone(),
                            from_field: conn_name.to_string(),
                            to_table: ref_table.to_string(),
                            cardinality: "HasOne".to_string(),
                            required: tf.required,
                            on_delete: "Cascade".to_string(),
                            label,
                            target_trait: None,
                            trait_source: Some(trait_name.clone()),
                        });
                    }
                }
            }
        }
    }
}

pub(crate) fn extract_record_table(field_type: &str) -> Option<&str> {
    if field_type.starts_with("record<") && field_type.ends_with('>') {
        return field_type
            .strip_prefix("record<")
            .and_then(|s| s.strip_suffix('>'));
    }
    if field_type.starts_with("record(") && field_type.ends_with(')') {
        return field_type
            .strip_prefix("record(")
            .and_then(|s| s.strip_suffix(')'));
    }
    None
}

pub(crate) fn json_scalar_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::new(),
        _ => v.to_string(),
    }
}

pub(crate) fn transfer_row_from_value(v: serde_json::Value) -> Option<OwnershipTransferRow> {
    Some(OwnershipTransferRow {
        id: json_scalar_string(v.get("id")?),
        from_owner_id: v
            .get("from_owner_id")
            .map(json_scalar_string)
            .unwrap_or_default(),
        from_owner_type: v
            .get("from_owner_type")
            .map(json_scalar_string)
            .unwrap_or_default(),
        to_owner_id: v
            .get("to_owner_id")
            .map(json_scalar_string)
            .unwrap_or_default(),
        to_owner_type: v
            .get("to_owner_type")
            .map(json_scalar_string)
            .unwrap_or_default(),
        transferred_at: v
            .get("transferred_at")
            .map(|t| valence_backend::rfc3339_from_json(t).unwrap_or_else(|| json_scalar_string(t)))
            .unwrap_or_default(),
        transferred_by: v
            .get("transferred_by")
            .map(json_scalar_string)
            .unwrap_or_default(),
        reason: v
            .get("reason")
            .and_then(|r| match r {
                serde_json::Value::Null => None,
                serde_json::Value::String(s) => Some(s.clone()),
                _ => Some(r.to_string()),
            })
            .filter(|s| !s.is_empty()),
    })
}

pub(crate) fn owner_entity_path_for_kind(
    registry: &SchemaRegistry,
    owner_kind: &str,
    owner_id: &str,
) -> Option<String> {
    let table = match owner_kind {
        "user" => "user",
        "application" => "application",
        "account" => "account",
        _ => return None,
    };
    if registry.get_schema(table).is_none() {
        return None;
    }
    Some(format!(
        "/valence/schema/{}/id/{}",
        table,
        urlencoding::encode(owner_id)
    ))
}

/// The viewer's user id, when the request actor is a signed-in user.
pub(crate) fn viewer_user_id(viewer_v: &valence::Valence) -> Option<String> {
    match viewer_v.actor() {
        valence::Actor::User { user_id } => Some(user_id.clone()),
        _ => None,
    }
}

/// Whether the viewer is the user `user_id`. Session actors may carry a `user:` prefix.
pub(crate) fn viewer_is_user(viewer_v: &valence::Valence, user_id: &str) -> bool {
    use super::my_data::bare_record_id;
    viewer_user_id(viewer_v)
        .is_some_and(|viewer| bare_record_id("user", &viewer) == bare_record_id("user", user_id))
}

/// Load a user's `user` and Lepton `user_profile` rows under the viewer's own Valence and
/// build the owner card's name, handle and email from the fields their policies allow.
///
/// `None` when the viewer may read neither row.
pub(crate) async fn load_owner_contact(
    user_id: &str,
    viewer_v: &valence::Valence,
) -> Option<valence_backend::OwnerContact> {
    use valence::query::{QueryCore, RecordPredicate};

    let user = match QueryCore::get_entity(
        "user",
        user_id,
        viewer_v,
        valence::use_!(r#"**Show a record on its detail page.** On a record's page in the **Valence console**, we **load the owner's user record** so the owner card can show their name, handle and email. Each shows only when the viewer may read it."#),
    )
    .await
    {
        Ok(Some(entity)) => Some(serde_json::Value::Object(entity.data.into_iter().collect())),
        _ => None,
    };

    let profile = if SchemaRegistry::global()
        .get_schema("user_profile")
        .is_some()
    {
        let ids: Vec<valence::IdOnlyRecord> = QueryCore::new("user_profile".to_string())
            .select(vec!["id".to_string()])
            .where_record(
                "user".to_string(),
                RecordPredicate::Equals(valence::RecordId::new("user", user_id)),
            )
            .limit(1)
            .execute(
                viewer_v,
                valence::use_!(r#"**Show a record on its detail page.** On a record's page in the **Valence console**, we **find the owner's profile** so the owner card can show the person's display name and handle instead of a raw id. Only the profile's id is read here; its fields load next under their own policies."#),
            )
            .await
            .unwrap_or_default();
        match ids.into_iter().next() {
            Some(row) => {
                let id = row
                    .id
                    .strip_prefix("user_profile:")
                    .map(str::to_string)
                    .unwrap_or(row.id);
                match QueryCore::get_entity(
                    "user_profile",
                    &id,
                    viewer_v,
                    valence::use_!(r#"**Show a record on its detail page.** On a record's page in the **Valence console**, we **load the owner's profile** so the owner card shows their display name, chat handle and contact email. Each field shows only when its own read policy lets the viewer see it."#),
                )
                .await
                {
                    Ok(Some(entity)) => {
                        Some(serde_json::Value::Object(entity.data.into_iter().collect()))
                    }
                    _ => None,
                }
            }
            None => None,
        }
    } else {
        None
    };

    valence_backend::owner_contact_from_records(user.as_ref(), profile.as_ref(), user_id)
}

/// Owner name shown when the viewer can't read the owner's user record.
pub(crate) const OWNER_HIDDEN: &str = "Owner hidden";

/// Owner as the hidden-record state shows it; "Owner hidden" for a user the viewer can't
/// read, `None` when the ownership row is incomplete.
pub(crate) async fn owner_summary_from_ownership(
    ownership: &serde_json::Value,
    viewer_v: &valence::Valence,
) -> Option<OwnerSummary> {
    let owner_kind = ownership.get("owner_type").and_then(|v| v.as_str())?;
    let owner_id = ownership.get("owner_id").and_then(|v| v.as_str())?;
    let owner_entity_path =
        owner_entity_path_for_kind(&SchemaRegistry::global(), owner_kind, owner_id);
    if owner_kind == "user" {
        Some(match load_owner_contact(owner_id, viewer_v).await {
            Some(contact) => OwnerSummary {
                name: contact.name,
                handle: contact.handle,
                email: contact.email,
                owner_entity_path,
            },
            None => OwnerSummary {
                name: OWNER_HIDDEN.to_string(),
                handle: String::new(),
                email: None,
                owner_entity_path: None,
            },
        })
    } else {
        Some(OwnerSummary {
            name: non_user_owner_name(owner_kind, owner_id),
            handle: owner_id.to_string(),
            email: None,
            owner_entity_path,
        })
    }
}

fn non_user_owner_name(owner_kind: &str, owner_id: &str) -> String {
    match owner_kind {
        "system" => "System".to_string(),
        kind => format!("{kind} {owner_id}"),
    }
}

pub(crate) async fn build_owner_from_ownership(
    ownership: &serde_json::Value,
    transfers: Vec<OwnershipTransferRow>,
    viewer_v: &valence::Valence,
) -> Owner {
    let owner_kind = ownership
        .get("owner_type")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let ownership_status = ownership
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let owner_id = ownership
        .get("owner_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let registry = SchemaRegistry::global();
    let owner_entity_path = owner_entity_path_for_kind(&registry, &owner_kind, &owner_id);

    let (name, email, handle) = if owner_kind == "user" {
        match load_owner_contact(&owner_id, viewer_v).await {
            Some(c) => (c.name, c.email, c.handle),
            None => (OWNER_HIDDEN.to_string(), None, String::new()),
        }
    } else {
        (
            non_user_owner_name(&owner_kind, &owner_id),
            None,
            owner_id.clone(),
        )
    };

    let is_viewer = owner_kind == "user" && viewer_is_user(viewer_v, &owner_id);
    let role = format!("{} · {}", owner_kind, ownership_status);

    Owner {
        id: owner_id.clone(),
        name,
        role,
        email,
        handle,
        is_viewer,
        owner_kind,
        ownership_status,
        owner_entity_path,
        transfers,
    }
}

/// Map URL or display input (e.g. `Counter`) to the registry's canonical table key (e.g. `counter`).
pub(crate) fn resolve_schema_table_name(name: &str) -> Option<String> {
    let registry = SchemaRegistry::global();
    let trimmed = name.trim();
    for n in registry.list_schemas() {
        if n.eq_ignore_ascii_case(trimmed) {
            return Some(n.to_string());
        }
    }
    None
}

/// Helper function to get full schema by name from registry
/// Returns structured schema data from the registry
/// Converts from valence::Schema to valence-app::server::Schema
pub(crate) fn get_schema_metadata_by_name(raw_name: &str) -> Option<Schema> {
    let registry = SchemaRegistry::global();

    let Some(name) = resolve_schema_table_name(raw_name) else {
        return None;
    };

    // Check if metadata exists first
    let metadata_exists = registry.get_schema(name.as_str()).is_some();
    if !metadata_exists {
        return None;
    }

    // get_full_schema() handles lazy parsing and caching automatically
    match registry.get_full_schema(name.as_str()) {
        Some(s) => {
            let mut schema: Schema = s.into();
            schema.inverse_connections = compute_inverse_connections(&schema.name);
            annotate_trait_sources(&mut schema);
            Some(schema)
        }
        None => None,
    }
}

pub(crate) fn resolve_table_for_schema(schema_name: &str) -> Result<String, ServerFnError> {
    validate_schema_name(schema_name).map_err(super::helpers::validation_error)?;
    let key = resolve_schema_table_name(schema_name).ok_or_else(|| {
        super::helpers::not_found_error(format!("Schema not found: {schema_name}"))
    })?;
    Ok(key)
}
