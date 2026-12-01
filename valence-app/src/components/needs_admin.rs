//! What a viewer without ValenceAdmin sees in place of an admin-only action.

use leptos::prelude::*;
use orbital::components::{Caption1, ThemeColor};

use crate::server::use_viewer_admin;

/// The Gauge page where a member asks a site owner for a permission.
pub const GAUGE_REQUESTS_PATH: &str = "/permission/requests";

/// One line saying what an action needs: "<what> needs ValenceAdmin. A site owner grants it
/// in Gauge."
#[component]
pub fn NeedsAdmin(
    /// What the action is, as a gerund phrase ("Starting an iter").
    what: &'static str,
) -> impl IntoView {
    view! {
        <div data-testid="valence-needs-admin">
            <Caption1 color=ThemeColor::NeutralForeground3>
                {format!("{what} needs ValenceAdmin. A site owner grants it in Gauge.")}
            </Caption1>
        </div>
    }
}

/// Renders `children` for ValenceAdmin, [`NeedsAdmin`] for everyone else, and nothing while
/// the check is still loading.
#[component]
pub fn AdminOnly(
    /// What the hidden action is, for [`NeedsAdmin`].
    what: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let admin = use_viewer_admin();
    move || match admin.get() {
        Some(true) => children().into_any(),
        Some(false) => view! { <NeedsAdmin what=what /> }.into_any(),
        None => ().into_any(),
    }
}
