//! A lab table with one registered iter, so the schema page's Iters card has a Start button
//! to show, hide and disable. The host runs without Chronon, so Start never runs it.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};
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
