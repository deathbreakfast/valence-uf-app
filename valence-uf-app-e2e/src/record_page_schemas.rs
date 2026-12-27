//! Schemas for the record page E2E suite: a readable record with an owner-only field, an
//! enum, a time, an indexed field and many-to-many tags.

#![allow(dead_code)]

use valence::privacy_policies::common::AUTHENTICATED;
use valence::privacy_policies::owner::OWNER_BY_USER_FIELD;
use valence::{valence_schema, valence_trait_schema, Database, DatabaseFromEngine, MEM_ENGINE_ID};

const CARD_DB: DatabaseFromEngine = Database::from_engine("default", MEM_ENGINE_ID);

valence_schema! {
    E2eCard {
        repository: "https://github.com/unified-field-dev/valence-uf-app",
        table: "e2e_card",
        version: "0.1.0",
        description: "E2E cards for the record page: an owner-only field, a status, a due time and tags",
        database: CARD_DB,
        policies: {
            read: { allow: [AUTHENTICATED] },
        },
        fields: [
            id: { r#type: FieldType::String, primary_key: true, required: true },
            user: { r#type: FieldType::String, required: true, indexed: true },
            title: { r#type: FieldType::String, required: true },
            status: { r#type: FieldType::Enum(&["open", "in_progress", "done"]), required: true },
            due_on: { r#type: FieldType::DateTime, required: false },
            private_note: {
                r#type: FieldType::String,
                required: false,
                policies: { read: { allow: [OWNER_BY_USER_FIELD] } },
            },
        ],
        connections: [
            tags: {
                table: "e2e_card_tag",
                cardinality: ManyToMany,
                edge_table: "e2e_card_tags",
                on_delete: Cascade,
            },
        ],
    }
}

valence_trait_schema! {
    E2eOwnedTag {
        repository: "https://github.com/unified-field-dev/valence-uf-app",
        fields: [
            tag_owner: { r#type: FieldType::String, required: false },
        ],
        policies: {
            read: { allow: [OWNER_BY_USER_FIELD] },
            update: { allow: [OWNER_BY_USER_FIELD] },
            delete: { allow: [OWNER_BY_USER_FIELD] },
        },
    }
}

valence_schema! {
    E2eCardTag {
        repository: "https://github.com/unified-field-dev/valence-uf-app",
        table: "e2e_card_tag",
        version: "0.1.0",
        description: "E2E tags a card links to",
        database: CARD_DB,
        traits: [E2eOwnedTag],
        policies: {
            read: { allow: [AUTHENTICATED] },
        },
        fields: [
            id: { r#type: FieldType::String, primary_key: true, required: true },
        ],
    }
}
