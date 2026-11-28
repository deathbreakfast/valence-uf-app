//! A lab table with one registered iter, so the schema page's Iters card has a Start button
//! to show, hide and disable. The host runs without Chronon, so Start never runs it.
//!
//! Signed-in members may read and delete its rows, so Delete this record has a record it can
//! queue end to end.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use valence::privacy_policies::common::{AUTHENTICATED, SYSTEM_ONLY};
use valence::{
    valence_schema, Database, DatabaseFromEngine, IterEvaluation, RecordId, Valence, MEM_ENGINE_ID,
};

/// Table the lab iter is registered on.
pub const ITER_LAB_TABLE: &str = "iter_note";

const ITER_LAB_DB: DatabaseFromEngine = Database::from_engine("default", MEM_ENGINE_ID);

/// Row shape for `iter_note`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IterNote {
    #[serde(default)]
    id: Option<RecordId>,
    seq: i64,
}

/// Lab iter: runs on every row and changes nothing.
pub struct LabNoopIter;

valence_schema! {
    IterNote {
        repository: "https://github.com/unified-field-dev/valence-uf-app",
        table: "iter_note",
        version: "0.1.0",
        description: "E2E table with one registered iter",
        database: ITER_LAB_DB,
        privacy: {
            gdpr_compliant: false,
        },
        policies: {
            read: { always_allow: [], allow: [AUTHENTICATED], block: [], always_block: [] },
            create: { always_allow: [], allow: [SYSTEM_ONLY], block: [], always_block: [] },
            update: { always_allow: [], allow: [SYSTEM_ONLY], block: [], always_block: [] },
            delete: { always_allow: [], allow: [AUTHENTICATED], block: [], always_block: [] },
        },
        fields: [
            id: { r#type: FieldType::String, primary_key: true, required: true },
            seq: { r#type: FieldType::Integer, required: true },
        ],
        iters: [LabNoopIter],
    }
}

impl LabNoopIter {
    /// Every row qualifies.
    pub async fn should_run(
        &self,
        _row: &IterNote,
        _valence: &Valence,
    ) -> valence::Result<IterEvaluation> {
        Ok(IterEvaluation::run("lab row"))
    }

    /// Changes nothing.
    pub async fn execute(&self, _row: &IterNote, _valence: &Valence) -> valence::Result<()> {
        Ok(())
    }
}

/// Insert one `iter_note` row and return its id.
pub async fn seed_iter_note(id: &str, system: &Valence) -> anyhow::Result<()> {
    let backend = system.backend_for_table(ITER_LAB_TABLE)?;
    backend
        .create_record(
            ITER_LAB_TABLE,
            serde_json::json!({ "id": { "table": ITER_LAB_TABLE, "id": id }, "seq": 1 }),
        )
        .await?;
    Ok(())
}
