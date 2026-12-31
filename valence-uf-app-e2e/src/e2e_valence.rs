//! Process-wide Valence + Higgs for Playwright and runtime_contract tests.
#![allow(dead_code, clippy::expect_used, clippy::unwrap_used)]

use std::sync::{Arc, Mutex, OnceLock};

use chrono::Utc;
use gauge::manifest_sync::{
    sync_permission_manifests, PermissionDomainInput, PermissionInput, PermissionManifestInput,
};
use gauge::service;
use gauge::super_user::SUPER_USER_GROUP_NAME;
use higgs::actor_policy::external_actor_json_policy;
use higgs::{HiggsConfig, HiggsValenceFactory};
use valence::{
    register_backend_logical_names, router_key, Actor, DatabaseBackend, DatabaseRouter,
    InMemoryBackend, Model, RegisterBackendLogicalNamesOptions, RouterValenceFactory,
    RouterValenceFactoryConfig, SchemaRegistry, Valence, ValenceFactory, MEM_ENGINE_ID,
    SQLITE_ENGINE_ID,
};
use valence_platform::deletion::run_service::DeletionService;
use valence_platform::{ValenceIterRun, ValenceIterRunStatus};

struct E2eState {
    router: Arc<DatabaseRouter>,
    higgs: Arc<HiggsConfig>,
    default_backend_key: String,
    fixtures: Mutex<FixtureIds>,
}

/// Stable fixture ids exposed to seed JSON / Playwright.
#[derive(Clone, Debug, Default)]
pub struct FixtureIds {
    pub schema_name: String,
    pub entity_id: String,
    pub trait_name: String,
    pub iter_run_id: String,
    pub deletion_run_id: String,
    pub iter_name: String,
}

static E2E_STATE: OnceLock<Arc<E2eState>> = OnceLock::new();

/// Lab fixture constants.
pub const E2E_SCHEMA_NAME: &str = "user";
pub const E2E_ENTITY_ID: &str = "admin";
pub const E2E_TRAIT_NAME: &str = "HasOwner";
pub const E2E_ITER_NAME: &str = "e2e_lab_iter";
/// `e2e_note` records owned by `admin` for the Your data page.
pub const E2E_MY_NOTE_IDS: [&str; 2] = ["e2e-my-note-1", "e2e-my-note-2"];
/// `e2e_bookmark` record owned by `admin` for the Your data page.
pub const E2E_MY_BOOKMARK_ID: &str = "e2e-my-bookmark-1";
/// `e2e_card` record the record page suite opens: owned by admin, two tags.
pub const E2E_CARD_ID: &str = "e2e-card-1";
/// Tags linked from [`E2E_CARD_ID`].
pub const E2E_CARD_TAG_IDS: [&str; 2] = ["e2e-tag-ops", "e2e-tag-venue"];
/// `e2e_note` record owned by `stranger`, which admin can't read.
pub const E2E_STRANGER_NOTE_ID: &str = "e2e-stranger-note";

struct HiggsFactory(RouterValenceFactory);

impl HiggsValenceFactory for HiggsFactory {
    fn build(&self, actor_json: &serde_json::Value) -> anyhow::Result<Valence> {
        self.0.build(actor_json).map_err(|e| anyhow::anyhow!("{e}"))
    }
}

fn prepare_env() {
    valence::deletion::register_noop_deletion_dispatcher_for_tests();
    valence::clear_for_test();
    // SAFETY: host boot only.
    unsafe {
        if std::env::var_os("VALENCE_OWNERSHIP_UNIFIED_FETCH").is_none() {
            std::env::set_var("VALENCE_OWNERSHIP_UNIFIED_FETCH", "0");
        }
    }
}

async fn seed_user(id: &str, email_verified: bool, valence: &Valence) {
    let now = Utc::now();
    let confirmed_at = email_verified.then_some(now);
    let user = lepton::generated::User::new(
        Some(lepton::generated::UserUserType::Person),
        Some("e2e-password-hash".to_string()),
        Some(lepton::generated::UserStatus::Active),
        None,
        None,
        confirmed_at,
        None,
        None,
        now,
        now,
    )
    .expect("build user");
    lepton::generated::User::upsert(
        id,
        user,
        valence,
        valence::use_!(r#"**Test:** Fixture **User** access in `e2e_valence` so the suite can arrange and assert persistence. CI and developers running the suite only."#),
    )
    .await
    .expect("upsert user");
}

async fn seed_super_user_with_member(system: &Valence, member_user_id: &str) {
    let super_group = gauge::generated::PermissionGroup::new(
        SUPER_USER_GROUP_NAME.to_string(),
        Some("super users".to_string()),
        Utc::now(),
        Utc::now(),
    )
    .expect("build super user group");
    let created = gauge::generated::PermissionGroup::upsert(
        "super_user_group",
        super_group,
        system,
        valence::use_!(r#"**Test:** Fixture **Permission Group** access in `e2e_valence` so the suite can arrange and assert persistence. CI and developers running the suite only."#),
    )
    .await
    .expect("upsert super user group");

    let member = lepton::generated::User::get(
        member_user_id,
        system,
        valence::use_!(r#"**Test:** Fixture **User** access in `e2e_valence` so the suite can arrange and assert persistence. CI and developers running the suite only."#),
    )
    .await
    .expect("query member")
    .expect("member exists");
    let principal = gauge::generated::PermissionUserPrincipal::upsert(
        &format!("user:{member_user_id}"),
        gauge::generated::PermissionUserPrincipal::new(
            member.id().expect("member id").clone(),
            member_user_id.to_string(),
        )
        .expect("new principal"),
        system,
        valence::use_!(r#"**Test:** Fixture **this data** access in `e2e_valence` so the suite can arrange and assert persistence. CI and developers running the suite only."#),
    )
    .await
    .expect("upsert principal");
    created
        .relate_to_owner_record(
            principal.id().expect("principal id"),
            system,
            valence::use_!(r#"**Test:** Fixture **owner edge** write in `e2e_valence` so the suite can arrange Gauge super-user membership. CI and developers running the suite only."#),
        )
        .await
        .expect("relate super owner");
    created
        .relate_to_member_record(
            principal.id().expect("principal id"),
            system,
            valence::use_!(r#"**Test:** Fixture **member edge** write in `e2e_valence` so the suite can arrange Gauge super-user membership. CI and developers running the suite only."#),
        )
        .await
        .expect("relate super member");
}

async fn demote_admin_from_super_user(system: &Valence) {
    let Some(super_group) = gauge::generated::PermissionGroup::get(
        "super_user_group",
        system,
        valence::use_!(r#"**Test:** Fixture **Permission Group** access in `e2e_valence` so the suite can arrange and assert persistence. CI and developers running the suite only."#),
    )
    .await
    .expect("get super user group") else {
        return;
    };
    let Some(principal) = gauge::generated::PermissionUserPrincipal::get(
        "user:admin",
        system,
        valence::use_!(r#"**Test:** Fixture **Permission User Principal** access in `e2e_valence` so the suite can arrange and assert persistence. CI and developers running the suite only."#),
    )
    .await
    .expect("get admin principal") else {
        return;
    };
    let pid = principal.id().expect("principal id").clone();
    let _ = super_group
        .unrelate_from_member_record(
            &pid,
            system,
            valence::use_!(r#"**Test:** Fixture **member edge** remove in `e2e_valence` so the suite can demote a user from super-user after grants. CI and developers running the suite only."#),
        )
        .await;
    let _ = super_group
        .unrelate_from_owner_record(
            &pid,
            system,
            valence::use_!(r#"**Test:** Fixture **owner edge** remove in `e2e_valence` so the suite can demote a user from super-user after grants. CI and developers running the suite only."#),
        )
        .await;
}

fn valence_admin_manifest() -> PermissionManifestInput {
    PermissionManifestInput {
        app_id: "valence".into(),
        domains: vec![PermissionDomainInput {
            key: "valence".into(),
            name: "Valence".into(),
            description: "Valence schema and operations administration".into(),
            permissions: vec![PermissionInput {
                name: "ValenceAdmin".into(),
                description: "Administer Valence iter, deletion, and entity mutations".into(),
            }],
        }],
    }
}

async fn grant_valence_admin(admin_ctx: &Valence, user_id: &str) {
    let perms = service::list_permissions(admin_ctx, None)
        .await
        .expect("list permissions");
    let valence_admin = perms
        .into_iter()
        .find(|p| p.name == "ValenceAdmin")
        .expect("ValenceAdmin after sync");
    service::grant_permission_to_user(&valence_admin.id, user_id, admin_ctx)
        .await
        .expect("grant ValenceAdmin");
}

async fn bootstrap_valence_fixtures(
    system: &Valence,
    admin: &Valence,
) -> anyhow::Result<FixtureIds> {
    // Seed iter runs as System (same as platform workers).
    let iter_run_id = uuid::Uuid::new_v4().to_string();
    let row = ValenceIterRun::new(
        E2E_ITER_NAME.to_string(),
        E2E_SCHEMA_NAME.to_string(),
        ValenceIterRunStatus::Pending,
        0,
        0,
        0,
        0,
        0,
        None,
        None,
        None,
        Utc::now(),
        serde_json::to_string(&Actor::User {
            user_id: "admin".into(),
        })
        .unwrap_or_else(|_| "\"unknown\"".into()),
        None,
        None,
        None,
    )
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    ValenceIterRun::upsert(
        &iter_run_id,
        row,
        system,
        valence::use_!(r#"**Test:** Fixture **Valence Iter Run** access in `e2e_valence` so the suite can arrange and assert persistence. CI and developers running the suite only."#),
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;

    let actor_json = serde_json::to_value(Actor::User {
        user_id: "admin".into(),
    })
    .expect("actor json");
    let deletion_run_id =
        DeletionService::create_run(E2E_SCHEMA_NAME, E2E_ENTITY_ID, actor_json, admin)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;

    // Prefer a registered trait from the linked schema inventory when present.
    let trait_name = valence::TraitRegistry::global()
        .list_traits()
        .into_iter()
        .next()
        .map(|t| t.to_string())
        .unwrap_or_else(|| E2E_TRAIT_NAME.to_string());

    Ok(FixtureIds {
        schema_name: E2E_SCHEMA_NAME.into(),
        entity_id: E2E_ENTITY_ID.into(),
        trait_name,
        iter_run_id,
        deletion_run_id,
        iter_name: E2E_ITER_NAME.into(),
    })
}

/// Records `admin` owns, so Your data has something to list.
///
/// The rows go straight to the table backend (fixture arrangement, not a request
/// path); `user` satisfies the schemas' owner read rule and the ownership row makes
/// them count as admin's.
async fn seed_my_data_records(system: &Valence) -> anyhow::Result<()> {
    use valence::owner_ref::{OwnerKind, OwnerRef};
    use valence::ownership::OwnershipService;

    let rows = [
        (
            "e2e_note",
            E2E_MY_NOTE_IDS[0],
            "Book the venue for the June meetup",
        ),
        ("e2e_note", E2E_MY_NOTE_IDS[1], "Order name badges"),
        ("e2e_bookmark", E2E_MY_BOOKMARK_ID, "Speaker list"),
    ];
    for (table, id, title) in rows {
        system
            .backend_for_table(table)
            .map_err(|e| anyhow::anyhow!("{e}"))?
            .upsert_record(
                table,
                id,
                serde_json::json!({ "id": id, "user": "admin", "title": title }),
            )
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let owner = OwnerRef {
            owner_id: "admin".to_string(),
            owner_kind: OwnerKind::User,
        };
        OwnershipService::ensure_active_ownership(table, id, owner, system)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
    }
    Ok(())
}

/// Seed the record page fixtures: a card admin owns with two tags, and a Lepton profile
/// that names admin. Rows go straight to the table backend (fixture arrangement, not a
/// request path); the edges and profile use the System fixture Valence.
async fn seed_record_page_records(system: &Valence) -> anyhow::Result<()> {
    use valence::owner_ref::{OwnerKind, OwnerRef};
    use valence::ownership::OwnershipService;
    use valence::RecordId;

    for tag in E2E_CARD_TAG_IDS {
        system
            .backend_for_table("e2e_card_tag")
            .map_err(|e| anyhow::anyhow!("{e}"))?
            .upsert_record("e2e_card_tag", tag, serde_json::json!({ "id": tag }))
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
    }
    system
        .backend_for_table("e2e_card")
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .upsert_record(
            "e2e_card",
            E2E_CARD_ID,
            serde_json::json!({
                "id": E2E_CARD_ID,
                "user": "admin",
                "title": "Book the venue for the June meetup",
                "status": "in_progress",
                "due_on": "2026-06-04T17:00:00Z",
                "private_note": "Ask about parking",
            }),
        )
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    OwnershipService::ensure_active_ownership(
        "e2e_card",
        E2E_CARD_ID,
        OwnerRef {
            owner_id: "admin".to_string(),
            owner_kind: OwnerKind::User,
        },
        system,
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    for tag in E2E_CARD_TAG_IDS {
        system
            .relate_edge(
                "e2e_card_tags",
                &RecordId::new("e2e_card", E2E_CARD_ID),
                &RecordId::new("e2e_card_tag", tag),
                valence::use_!(r#"**Test:** Fixture **card tag edge** write in `e2e_valence` so the record page suite has one link per related record. CI and developers running the suite only."#),
            )
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
    }

    seed_user("stranger", true, system).await;
    system
        .backend_for_table("e2e_note")
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .upsert_record(
            "e2e_note",
            E2E_STRANGER_NOTE_ID,
            serde_json::json!({ "id": E2E_STRANGER_NOTE_ID, "user": "stranger", "title": "Private" }),
        )
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    OwnershipService::ensure_active_ownership(
        "e2e_note",
        E2E_STRANGER_NOTE_ID,
        OwnerRef {
            owner_id: "stranger".to_string(),
            owner_kind: OwnerKind::User,
        },
        system,
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;

    let now = Utc::now();
    let profile = lepton::generated::UserProfile::new(
        RecordId::new("user", "admin"),
        "Avery Admin".into(),
        "Avery Admin".into(),
        now,
        now,
        None,
    )
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    lepton::generated::UserProfile::create(
        profile,
        system,
        valence::use_!(r#"**Test:** Fixture **User Profile** save in `e2e_valence` so the owner card can show a display name. CI and developers running the suite only."#),
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(())
}

/// Build shared Valence/Higgs once and seed baseline fixtures.
pub async fn init_e2e_valence() {
    if E2E_STATE.get().is_some() {
        return;
    }

    prepare_env();
    valence_app::register_valence_platform_admin();

    let backend: Arc<dyn DatabaseBackend> = Arc::new(InMemoryBackend::new());
    let mut router = DatabaseRouter::new();
    register_backend_logical_names(
        &mut router,
        Arc::clone(&backend),
        gauge::embedded_surreal::EMBEDDED_SURREAL_LOGICAL_NAMES,
        RegisterBackendLogicalNamesOptions {
            register_alias_engine_id: Some(SQLITE_ENGINE_ID),
        },
    );
    router.register(
        router_key(gauge::embedded_surreal::LOGICAL_NAME, SQLITE_ENGINE_ID),
        Arc::clone(&backend),
    );
    let router = Arc::new(router);
    let default_key = router_key(gauge::embedded_surreal::LOGICAL_NAME, MEM_ENGINE_ID);

    let system = Valence::builder()
        .database_router(Arc::clone(&router))
        .default_backend_key(default_key.clone())
        .with_actor(Actor::System {
            operation: "e2e_valence_host".into(),
        })
        .build()
        .expect("e2e Valence");

    seed_user("admin", true, &system).await;
    seed_user("outsider", true, &system).await;
    seed_user("unverified", false, &system).await;
    seed_super_user_with_member(&system, "admin").await;

    sync_permission_manifests(&system, &[valence_admin_manifest()])
        .await
        .expect("sync ValenceAdmin manifest");

    let admin_ctx = system.with_actor(Actor::User {
        user_id: "admin".to_string(),
    });
    grant_valence_admin(&admin_ctx, "admin").await;
    demote_admin_from_super_user(&system).await;

    let fixtures = bootstrap_valence_fixtures(&system, &admin_ctx)
        .await
        .expect("bootstrap valence fixtures");
    seed_my_data_records(&system)
        .await
        .expect("seed Your data records");
    seed_record_page_records(&system)
        .await
        .expect("seed record page records");

    // Ensure linked crates registered the user schema used by fixtures.
    let schemas = SchemaRegistry::global().list_schemas();
    assert!(
        schemas.iter().any(|s| *s == E2E_SCHEMA_NAME),
        "SchemaRegistry must include `{E2E_SCHEMA_NAME}` when lepton is linked; got {schemas:?}"
    );
    let probe_table = data_use_probe_product::PROBE_TABLE;
    assert!(
        schemas.iter().any(|s| *s == probe_table),
        "SchemaRegistry must include `{probe_table}` from the linked data-use probe; got {schemas:?}"
    );

    let factory: Arc<dyn HiggsValenceFactory> = Arc::new(HiggsFactory(RouterValenceFactory::new(
        Arc::clone(&router),
        RouterValenceFactoryConfig::new(default_key.clone())
            .actor_json_policy(external_actor_json_policy()),
    )));
    let higgs = Arc::new(
        HiggsConfig::builder()
            .valence_factory_arc(factory)
            .build()
            .expect("e2e HiggsConfig"),
    );

    let state = Arc::new(E2eState {
        router,
        higgs,
        default_backend_key: default_key,
        fixtures: Mutex::new(fixtures),
    });
    let _ = E2E_STATE.set(state);
}

fn state() -> Arc<E2eState> {
    E2E_STATE
        .get()
        .expect("init_e2e_valence must run first")
        .clone()
}

pub fn e2e_router() -> Arc<DatabaseRouter> {
    Arc::clone(&state().router)
}

pub fn e2e_higgs_config() -> Arc<HiggsConfig> {
    Arc::clone(&state().higgs)
}

/// Runs created fresh for each seed call, so specs that cancel or delete don't share state.
/// Every value is made up.
#[derive(Clone, Debug, Default)]
pub struct RunFixtureIds {
    /// A pending iter run Cancel applies to.
    pub pending_iter_run_id: String,
    /// A completed iter run (no Cancel).
    pub completed_iter_run_id: String,
    /// A queued deletion run with a reason and a ticket.
    pub request_deletion_run_id: String,
    /// A failed deletion run with a stored Restrict failure.
    pub failed_deletion_run_id: String,
    /// A throwaway `iter_note` record for Delete this record.
    pub deletable_entity_id: String,
}

async fn seed_iter_run(
    system: &Valence,
    status: ValenceIterRunStatus,
    counts: [i64; 5],
    initiated_by: &str,
) -> anyhow::Result<String> {
    let run_id = uuid::Uuid::new_v4().to_string();
    let [total, scanned, processed, skipped, failed] = counts;
    let row = ValenceIterRun::new(
        E2E_ITER_NAME.to_string(),
        E2E_SCHEMA_NAME.to_string(),
        status,
        total,
        scanned,
        processed,
        skipped,
        failed,
        None,
        None,
        None,
        Utc::now(),
        serde_json::to_string(&Actor::User {
            user_id: initiated_by.into(),
        })
        .unwrap_or_else(|_| "\"unknown\"".into()),
        None,
        None,
        None,
    )
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    ValenceIterRun::upsert(
        &run_id,
        row,
        system,
        valence::use_!(r#"**Test:** Fixture **Valence Iter Run** access in `e2e_valence` so the suite can arrange and assert persistence. CI and developers running the suite only."#),
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(run_id)
}

/// Create the per-seed runs and records described on [`RunFixtureIds`].
pub async fn fresh_run_fixtures() -> anyhow::Result<RunFixtureIds> {
    let system = e2e_system_valence();
    let admin = e2e_admin_valence();
    let tag = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();

    // The pending run and the request run below belong to the plain member "outsider": runs
    // are visible to their requester and to platform admins, and the specs that check what a
    // non-admin sees need a run that member can open.
    let pending_iter_run_id = seed_iter_run(
        &system,
        ValenceIterRunStatus::Pending,
        [40, 10, 8, 1, 1],
        crate::gate_demos::E2E_OUTSIDER_USER,
    )
    .await?;
    let completed_iter_run_id = seed_iter_run(
        &system,
        ValenceIterRunStatus::Completed,
        [40, 40, 36, 4, 0],
        "admin",
    )
    .await?;

    let actor_json = serde_json::to_value(Actor::User {
        user_id: "admin".into(),
    })?;

    let request_root = format!("e2e_req_{tag}");
    seed_user(&request_root, true, &system).await;
    // The session actor for "outsider" carries the prefixed id, so the run names that.
    let outsider = Actor::User {
        user_id: crate::gate_demos::E2E_OUTSIDER_USER.into(),
    };
    let outsider_actor_json = serde_json::to_value(&outsider)?;
    let request_deletion_run_id = DeletionService::create_run(
        E2E_SCHEMA_NAME,
        &request_root,
        outsider_actor_json,
        &system.with_actor(outsider),
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    DeletionService::merge_run(
        &request_deletion_run_id,
        serde_json::json!({
            "reason": "Closed the e2e account",
            "ticket": "E2E-101",
            "due_at": Utc::now() + chrono::Duration::days(30),
        }),
        &admin,
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;

    let failed_root = format!("e2e_fail_{tag}");
    seed_user(&failed_root, true, &system).await;
    let failed_deletion_run_id =
        DeletionService::create_run(E2E_SCHEMA_NAME, &failed_root, actor_json, &admin)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
    DeletionService::merge_run(
        &failed_deletion_run_id,
        serde_json::json!({
            "status": "failed",
            "reason": "Club closed its e2e workspace",
            "failure_kind": "restrict_violation",
            "failure_table": "invoice",
            "failure_message": "1 record(s) in invoice.account still point here through invoice_account",
        }),
        &admin,
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;

    let deletable_entity_id = format!("e2e_del_{tag}");
    crate::iter_lab_schema::seed_iter_note(&deletable_entity_id, &system).await?;

    Ok(RunFixtureIds {
        pending_iter_run_id,
        completed_iter_run_id,
        request_deletion_run_id,
        failed_deletion_run_id,
        deletable_entity_id,
    })
}

pub fn e2e_fixtures() -> FixtureIds {
    state().fixtures.lock().expect("fixtures").clone()
}

pub fn store_fixtures(fixtures: FixtureIds) {
    *state().fixtures.lock().expect("fixtures") = fixtures;
}

pub fn e2e_system_valence() -> Valence {
    Valence::builder()
        .database_router(e2e_router())
        .default_backend_key(state().default_backend_key.clone())
        .with_actor(Actor::System {
            operation: "e2e_seed".into(),
        })
        .build()
        .expect("system valence")
}

pub fn e2e_admin_valence() -> Valence {
    e2e_system_valence().with_actor(Actor::User {
        user_id: "admin".into(),
    })
}

pub fn e2e_outsider_valence() -> Valence {
    e2e_system_valence().with_actor(Actor::User {
        user_id: "outsider".into(),
    })
}
