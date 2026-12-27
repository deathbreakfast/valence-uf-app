use leptos::prelude::*;
use orbital::components::{Body1, Card, CardContent, EmptyState};
use orbital::primitives::*;

use crate::components::ValenceHelpCardHeader;
use crate::policy_words::policy_allows;
use crate::server::SchemaPrivacyCardData;

/// An action name for the table: `read` → "Read".
fn action_words(action: &str) -> String {
    let mut chars = action.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Policies it adds: one row per rule the trait puts on schemas that carry it.
#[component]
pub fn TraitPoliciesCard(policies: Option<SchemaPrivacyCardData>) -> impl IntoView {
    let rows = policies.map(|p| p.rows).unwrap_or_default();
    let body = if rows.is_empty() {
        view! {
            <EmptyState message="This trait adds no policies" description="Schemas that carry it keep only their own rules." />
        }
        .into_any()
    } else {
        let rows = rows
            .into_iter()
            .map(|r| {
                let allows = r
                    .policy
                    .description
                    .clone()
                    .filter(|d| !d.trim().is_empty())
                    .unwrap_or_else(|| policy_allows(&r.action, &r.bucket, &r.policy.name));
                view! {
                    <TableRow attr:data-testid="valence-trait-policy-row">
                        <TableCell><Body1>{action_words(&r.action)}</Body1></TableCell>
                        <TableCell><Body1><code>{r.policy.name.clone()}</code></Body1></TableCell>
                        <TableCell><Body1>{allows}</Body1></TableCell>
                    </TableRow>
                }
            })
            .collect_view();
        view! {
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHeaderCell>"Action"</TableHeaderCell>
                        <TableHeaderCell>"Policy"</TableHeaderCell>
                        <TableHeaderCell>"What it allows"</TableHeaderCell>
                    </TableRow>
                </TableHeader>
                <TableBody>{rows}</TableBody>
            </Table>
        }
        .into_any()
    };
    view! {
        <div id="valence-trait-policies" data-testid="valence-trait-policies-card">
            <Card>
                <ValenceHelpCardHeader
                    title="Policies it adds"
                    description="Rules every schema with this trait gets."
                />
                <CardContent>{body}</CardContent>
            </Card>
        </div>
    }
}
