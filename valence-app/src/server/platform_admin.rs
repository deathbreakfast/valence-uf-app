//! Who counts as a platform admin for Valence Platform's deletion and iter run policies.
//!
//! Valence Platform lets platform admins read and manage every run, but asks the host who they
//! are. Here that is anyone holding the `ValenceAdmin` Gauge permission, the same people who
//! see the ops console and can change storage settings.

use std::sync::Arc;

use async_trait::async_trait;
use valence::Valence;
use valence_backend::VALENCE_ADMIN_PERMISSION;
use valence_platform::access::{register_platform_admin_check, PlatformAdminCheck};

/// [`PlatformAdminCheck`] backed by the `ValenceAdmin` Gauge permission.
///
/// Reads with Gauge's raw walks: the check runs inside a privacy policy, where the typed
/// `actor_can` would re-enter privacy and recurse.
#[derive(Debug, Clone, Copy)]
struct ValenceAdminCheck;

#[async_trait]
impl PlatformAdminCheck for ValenceAdminCheck {
    async fn is_platform_admin(&self, v: &Valence) -> valence::Result<bool> {
        gauge::actor_can_raw::actor_can_raw(v, VALENCE_ADMIN_PERMISSION)
            .await
            .map_err(|e| valence::Error::Privacy(format!("ValenceAdmin raw check failed: {e}")))
    }
}

/// Registers `ValenceAdmin` holders as Valence Platform's platform admins.
///
/// Hosts call this once at boot, before serving requests or starting deletion and iter workers.
/// A second call is ignored by Valence Platform with a warning.
pub fn register_valence_platform_admin() {
    register_platform_admin_check(Arc::new(ValenceAdminCheck));
}
