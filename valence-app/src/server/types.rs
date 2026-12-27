//! DTOs shared by Valence UI pages and `#[server]` functions.
//!
//! These types only depend on `serde` so they compile for both SSR and hydrate.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaPrivacy {
    pub read: String,
    pub write: String,
}

/// Foreign key reference
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForeignKeyRef {
    pub ref_table: String,
    pub field: String,
}

/// Schema field definition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaField {
    pub name: String,
    pub field_type: String,
    pub primary: bool,
    pub nullable: bool,
    pub indexed: bool,
    pub unique: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fk: Option<ForeignKeyRef>,
    /// When this field was inherited from a Valence trait, the trait name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trait_source: Option<String>,
}

/// Edge/relationship definition (deprecated — use SchemaConnection)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaEdge {
    pub from_field: String,
    pub to_table: String,
    pub label: String,
}

/// Connection/relationship definition (replaces SchemaEdge)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaConnection {
    pub name: String,
    pub from_table: String,
    pub from_field: String,
    pub to_table: String,
    pub cardinality: String,
    pub required: bool,
    pub on_delete: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_trait: Option<String>,
    /// When this connection was inherited from a Valence trait, the trait name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trait_source: Option<String>,
}

/// Table-level TTL policy (if declared by schema).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaTtlPolicy {
    pub seconds: u64,
    pub mode: String,
}

/// Inbound connection discovered by scanning the quark SchemaRegistry.
/// Represents another schema's connection that points TO the current schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InverseSchemaConnection {
    pub from_table: String,
    pub from_field: String,
    pub cardinality: String,
    pub label: String,
}

/// Resolved inverse connection for the entity page, including the actual
/// referencing record IDs found via DB query.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InverseConnectionData {
    pub from_table: String,
    pub from_field: String,
    pub label: String,
    pub referencing_ids: Vec<String>,
    pub privacy_restricted: bool,
}

/// Schema metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaMeta {
    pub retention: String,
    pub row_count: u64,
    pub owner: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Canonical Git repository URL for View source links.
    pub repository: String,
}

/// Complete schema definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schema {
    pub name: String,
    pub databases: Vec<String>,
    pub privacy: SchemaPrivacy,
    pub fields: Vec<SchemaField>,
    #[serde(default)]
    pub edges: Vec<SchemaEdge>,
    /// First-class connections (preferred over edges)
    #[serde(default)]
    pub connections: Vec<SchemaConnection>,
    /// Inbound connections from other schemas (computed via quark registry scan)
    #[serde(default)]
    pub inverse_connections: Vec<InverseSchemaConnection>,
    /// Valence traits included by this schema (e.g. `["Named", "HasOwner"]`).
    #[serde(default)]
    pub traits: Vec<String>,
    /// Registered [`valence::ValenceIter`] types (`iters: [...]` in schema DSL).
    #[serde(default)]
    pub iters: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl: Option<SchemaTtlPolicy>,
    pub meta: SchemaMeta,
}

/// UI display for a privacy policy rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDisplay {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// When this policy was inherited from a Valence trait, the trait name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trait_source: Option<String>,
}

/// One row in the schema privacy table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDisplayRow {
    pub action: String,
    pub bucket: String,
    pub policy: PolicyDisplay,
}

/// Schema privacy policy card data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaPrivacyCardData {
    pub rows: Vec<PolicyDisplayRow>,
}

/// UI display for an evaluated privacy policy rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyEval {
    pub name: String,
    pub passes: bool,
    /// When this policy was inherited from a Valence trait, the trait name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trait_source: Option<String>,
}

/// One row in the entity privacy evaluation table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyEvalRow {
    pub action: String,
    pub bucket: String,
    pub policy: PolicyEval,
}

/// Entity privacy evaluation card data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityPrivacyEvalCardData {
    pub rows: Vec<PolicyEvalRow>,
    /// Request actor label used for evaluation (not client-selectable).
    pub viewer_label: String,
}

// -- Trait types ----------------------------------------------------------

/// A single field defined by a Valence trait.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraitFieldInfo {
    pub name: String,
    pub field_type: String,
    pub required: bool,
}

/// Full detail for a single Valence trait (used by the trait detail page).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraitDetail {
    pub name: String,
    /// Canonical Git repository URL for View source links.
    pub repository: String,
    pub fields: Vec<TraitFieldInfo>,
    pub connections: Vec<SchemaConnection>,
    pub implementors: Vec<String>,
    /// Entity-level privacy policies declared by this trait.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policies: Option<SchemaPrivacyCardData>,
}

/// One field a schema marks `personal: true`, for the Data uses page.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PersonalFieldRow {
    pub name: String,
    pub field_type: String,
}

/// One declared data-use row for schema / trait / Unscoped UI surfaces.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DataUseRow {
    pub purpose: String,
    pub file: String,
    pub line: u32,
    pub crate_name: String,
    /// `read` | `create` | `update` | `delete` | `referenced_read` | `referenced_update`
    pub op: String,
    pub method: String,
    /// When this row is shown on a schema page via trait fan-out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via_trait: Option<String>,
    /// Initiating schema when this row is a Referenced Read/Update on the peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_schema: Option<String>,
    /// GitHub-style blob URL on the default branch.
    pub source_url: String,
    /// True for the console's own reads (declared in this app).
    #[serde(default)]
    pub console: bool,
    /// Which schemas an Unscoped read can reach; set on the Unscoped uses page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reach: Option<DataUseReach>,
}

/// The schemas a cross-schema read can touch, for the Unscoped uses page.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DataUseReach {
    /// What to show in the Can reach column.
    pub label: String,
    /// True when a reachable schema carries the `owned_by_user` trait.
    pub user_data: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRecord {
    pub id: String,
    pub values: BTreeMap<String, String>,
    /// Related record ids per connection field, one entry per related record.
    #[serde(default)]
    pub links: BTreeMap<String, Vec<String>>,
}

/// Sample record containing only the ID field
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SampleRecord {
    pub id: String,
    /// RFC 3339 created time, from the ownership row or a ULID-style id.
    #[serde(default)]
    pub created_at: Option<String>,
}

/// One row from `valence_ownership_transfer` (shown on the entity page).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnershipTransferRow {
    pub id: String,
    pub from_owner_id: String,
    pub from_owner_type: String,
    pub to_owner_id: String,
    pub to_owner_type: String,
    pub transferred_at: String,
    pub transferred_by: String,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Owner/user info shown on the entity page
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Owner {
    pub id: String,
    pub name: String,
    pub role: String,
    /// Contact email, only when the viewer may read it.
    #[serde(default)]
    pub email: Option<String>,
    pub handle: String,
    /// True when the owner is the person viewing the page.
    #[serde(default)]
    pub is_viewer: bool,
    /// Raw `owner_type` from `valence_data_ownership` (e.g. `user`, `system`).
    #[serde(default)]
    pub owner_kind: String,
    /// `status` from `valence_data_ownership` (e.g. `active`, `pending_deletion`).
    #[serde(default)]
    pub ownership_status: String,
    /// When the owner maps to a known Valence table, link target for the owner entity page.
    #[serde(default)]
    pub owner_entity_path: Option<String>,
    #[serde(default)]
    pub transfers: Vec<OwnershipTransferRow>,
}

/// Active deletion request info shown on the entity page
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeletionRequest {
    pub id: String,
    pub requested_at: String,
    pub status: String,
}

/// Full payload needed by the entity page
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityView {
    pub schema: Schema,
    pub record: EntityRecord,
    pub owner: Owner,
    pub deletions: Vec<DeletionRequest>,
    /// Fields hidden by privacy policies (viewer lacks permission)
    #[serde(default)]
    pub hidden_fields: Vec<String>,
    /// For each hidden field, the read policy that hid it.
    #[serde(default)]
    pub hidden_field_policies: BTreeMap<String, String>,
    /// Resolved inverse connections with referencing record IDs
    #[serde(default)]
    pub inverse_connections: Vec<InverseConnectionData>,
}

/// An owner as the hidden-record state shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnerSummary {
    pub name: String,
    pub handle: String,
    /// Only when the viewer may read it.
    pub email: Option<String>,
    /// Link to the owner's own record page, when the owner is a known schema.
    pub owner_entity_path: Option<String>,
}

/// A record that exists but whose read policy denies the viewer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HiddenRecord {
    pub schema_name: String,
    pub entity_id: String,
    /// The read policy that hides it.
    pub policy: String,
    /// `None` when the viewer can't read the owner's user record either.
    pub owner: Option<OwnerSummary>,
    /// RFC 3339 created time, when the ownership row or the id carries one.
    pub created_at: Option<String>,
    pub deletions: Vec<DeletionRequest>,
}

/// What the entity page can show for a schema and id.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EntityViewResult {
    /// The viewer may read the record.
    Found(Box<EntityView>),
    /// The record exists and its read policy denies the viewer.
    Hidden(HiddenRecord),
    /// No record in `schema_name` has this id (or the schema is unknown).
    Missing { schema_name: String },
}
