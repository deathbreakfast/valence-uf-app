//! Record-page fixtures: an owner-only note with tags, an owner profile and
//! ownership rows, so Playwright can open a record as its owner (Found) and as
//! someone else (Hidden).

use std::sync::Arc;

use chrono::Utc;
use valence::privacy_policies::common::SYSTEM_ONLY;
use valence::privacy_policies::owner::OWNER_BY_USER_FIELD;
use valence::{
    valence_schema, valence_trait_schema, Actor, Database, DatabaseBackend, DatabaseFromEngine,
    Model, OwnerRef, OwnershipService, RecordId, Valence, MEM_ENGINE_ID,
};

const RECORDS_DB: DatabaseFromEngine = Database::from_engine("default", MEM_ENGINE_ID);

/// Table of the owner-only note.
pub const E2E_NOTE_TABLE: &str = "e2e_note";
/// A note owned by `admin`. The ULID part encodes its creation time.
pub const E2E_NOTE_ID: &str = "nt_01JQ8Z5Y6M8K3T2V1W0X9Y8Z7A";
/// A note owned by `outsider`, so `admin` sees it hidden.
pub const E2E_OTHER_NOTE_ID: &str = "nt_01JQ8Z5Y6M8K3T2V1W0X9Y8Z7B";
/// Display name seeded on `admin`'s profile.
pub const E2E_ADMIN_DISPLAY_NAME: &str = "Avery Admin";
/// Tags linked to the note, one link each on its page.
pub const E2E_NOTE_TAGS: [&str; 2] = ["tg_events", "tg_q2"];

/// Trait that gives a schema a `user` owner and owner-only policies.
pub const E2E_OWNED_TRAIT: &str = "OwnedByUser";

valence_trait_schema! {
    OwnedByUser {
        repository: "https://github.com/unified-field-dev/valence-uf-app",
        fields: [
            user: { r#type: FieldType::Record("user"), required: true },
        ],
        connections: [
            user: { table: "user", cardinality: HasOne, on_delete: Cascade },
        ],
        policies: {
            read: { allow: [OWNER_BY_USER_FIELD] },
            update: { allow: [OWNER_BY_USER_FIELD] },
            delete: { allow: [OWNER_BY_USER_FIELD] },
        },
    }
}

valence_schema! {
    E2eNote {
        repository: "https://github.com/unified-field-dev/valence-uf-app",
        table: "e2e_note",
        version: "0.1.0",
        description: "E2E record-page fixture: a note only its user can read",
        database: RECORDS_DB,
        traits: [OwnedByUser],
        policies: {
            read: {
                always_allow: [],
                allow: [OWNER_BY_USER_FIELD],
                block: [],
                always_block: [],
            },
            create: { always_allow: [], allow: [SYSTEM_ONLY], block: [], always_block: [] },
            update: { always_allow: [], allow: [SYSTEM_ONLY], block: [], always_block: [] },
            delete: { always_allow: [], allow: [SYSTEM_ONLY], block: [], always_block: [] },
        },
        fields: [
            id: { r#type: FieldType::String, primary_key: true, required: true },
            title: { r#type: FieldType::String, required: true, indexed: true },
            due_on: { r#type: FieldType::DateTime, required: false },
        ],
        connections: [
            tags: {
                table: "tag",
                cardinality: ManyToMany,
                edge_table: "e2e_note_tag",
                on_delete: Cascade,
            },
        ],
    }
}

/// Seed the note, its tags, `admin`'s profile and the ownership rows.
///
/// Writes go straight to the in-memory backend (test setup, no request actor).
pub async fn seed_record_fixtures(backend: &Arc<dyn DatabaseBackend>, system: &Valence) {
    let due_on = Utc::now().timestamp_millis();
    backend
        .upsert_record(
            E2E_NOTE_TABLE,
            E2E_NOTE_ID,
            serde_json::json!({
                "id": E2E_NOTE_ID,
                "user": "user:admin",
                "title": "Book the venue for the June meetup",
                "due_on": due_on,
            }),
        )
        .await
        .expect("seed e2e_note");
    backend
        .upsert_record(
            E2E_NOTE_TABLE,
            E2E_OTHER_NOTE_ID,
            serde_json::json!({
                "id": E2E_OTHER_NOTE_ID,
                "user": "user:outsider",
                "title": "Outsider's private note",
                "due_on": due_on,
            }),
        )
        .await
        .expect("seed other e2e_note");
    let note = RecordId::new(E2E_NOTE_TABLE, E2E_NOTE_ID);
    for tag in E2E_NOTE_TAGS {
        backend
            .upsert_record("tag", tag, serde_json::json!({ "id": tag }))
            .await
            .expect("seed tag");
        backend
            .relate_edge(&note, "e2e_note_tag", &RecordId::new("tag", tag))
            .await
            .expect("relate note tag");
    }

    let admin = OwnerRef::from_actor(&Actor::User {
        user_id: "admin".into(),
    });
    OwnershipService::ensure_active_ownership(E2E_NOTE_TABLE, E2E_NOTE_ID, admin.clone(), system)
        .await
        .expect("note ownership");
    let outsider = OwnerRef::from_actor(&Actor::User {
        user_id: "outsider".into(),
    });
    OwnershipService::ensure_active_ownership(E2E_NOTE_TABLE, E2E_OTHER_NOTE_ID, outsider, system)
        .await
        .expect("other note ownership");
    OwnershipService::ensure_active_ownership("user", "admin", admin, system)
        .await
        .expect("admin user ownership");

    let user = lepton::generated::User::get(
        "admin",
        system,
        valence::use_!(r#"**Test:** Fixture **User** access in `records_fixtures` so the suite can attach a profile to the admin user. CI and developers running the suite only."#),
    )
    .await
    .expect("query admin")
    .expect("admin exists");
    let now = Utc::now();
    let profile = lepton::generated::UserProfile::new(
        user.id().expect("admin id").clone(),
        E2E_ADMIN_DISPLAY_NAME.to_string(),
        E2E_ADMIN_DISPLAY_NAME.to_string(),
        now,
        now,
        None,
    )
    .expect("build profile");
    lepton::generated::UserProfile::upsert(
        "profile_admin",
        profile,
        system,
        valence::use_!(r#"**Test:** Fixture **User Profile** access in `records_fixtures` so the owner card can show a display name. CI and developers running the suite only."#),
    )
    .await
    .expect("upsert admin profile");
}
