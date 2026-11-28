use leptos::prelude::*;
use orbital::components::{Body1, Caption1, Card, CardContent, EmptyState};
use orbital::primitives::*;

use crate::components::{
    policy_allows, policy_audience, ValenceHelpCardHeader, ValenceHelpColumnHeader,
};
use crate::server::{PolicyDisplayRow, SchemaPrivacyCardData};

/// "Read" for `read`.
fn action_label(action: &str) -> String {
    let mut chars = action.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

/// What a trait policy row allows, in a sentence.
///
/// Allow rules with a known audience read as "<who> can <verb> them."; block rules
/// and rules with no known audience use the rule's own description when it has one.
fn allows_text(row: &PolicyDisplayRow) -> String {
    let is_allow = row.bucket.ends_with("allow");
    let known = policy_audience(&row.policy.name) != "Only readers its policy allows";
    if is_allow && known {
        return policy_allows(&row.policy.name, &row.action);
    }
    match (&row.policy.description, is_allow) {
        (Some(description), _) => description.clone(),
        (None, true) => policy_allows(&row.policy.name, &row.action),
        (None, false) => format!("Blocks matching callers from {}.", row.action),
    }
}

/// "Policies it adds": the privacy rules every schema with this trait gets.
#[component]
pub fn TraitPoliciesCard(policies: Option<SchemaPrivacyCardData>) -> impl IntoView {
    let rows = policies.map(|p| p.rows).unwrap_or_default();
    let body = if rows.is_empty() {
        view! { <EmptyState message="This trait adds no policies" /> }.into_any()
    } else {
        let rows = rows
            .into_iter()
            .map(|row| {
                let allows = allows_text(&row);
                view! {
                    <TableRow attr:data-testid="valence-trait-policy-row">
                        <TableCell><Body1>{action_label(&row.action)}</Body1></TableCell>
                        <TableCell><Body1>{row.policy.name.clone()}</Body1></TableCell>
                        <TableCell><Caption1>{allows}</Caption1></TableCell>
                    </TableRow>
                }
            })
            .collect_view();
        view! {
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHeaderCell><ValenceHelpColumnHeader label="Action" /></TableHeaderCell>
                        <TableHeaderCell><ValenceHelpColumnHeader label="Policy" /></TableHeaderCell>
                        <TableHeaderCell><ValenceHelpColumnHeader label="What it allows" /></TableHeaderCell>
                    </TableRow>
                </TableHeader>
                <TableBody>{rows}</TableBody>
            </Table>
        }
        .into_any()
    };

    view! {
        <div id="valence-trait-policies" data-testid="valence-trait-policies-card" style="width: 100%;">
            <Card>
                <ValenceHelpCardHeader
                    title="Policies it adds"
                    description="Every schema with this trait gets these."
                />
                <CardContent>{body}</CardContent>
            </Card>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{action_label, allows_text};
    use crate::server::{PolicyDisplay, PolicyDisplayRow};

    fn row(action: &str, bucket: &str, name: &str, description: Option<&str>) -> PolicyDisplayRow {
        PolicyDisplayRow {
            action: action.into(),
            bucket: bucket.into(),
            policy: PolicyDisplay {
                name: name.into(),
                description: description.map(str::to_string),
                trait_source: None,
            },
        }
    }

    #[test]
    fn known_allow_rules_read_as_sentences() {
        assert_eq!(
            allows_text(&row("read", "allow", "allow_owner", Some("Owner check"))),
            "The owner can read them."
        );
        assert_eq!(
            allows_text(&row("update", "always_allow", "system_only", None)),
            "The system can change them."
        );
    }

    #[test]
    fn unknown_rules_use_their_description_sad() {
        assert_eq!(
            allows_text(&row(
                "read",
                "block",
                "deny_anonymous",
                Some("Block anonymous readers")
            )),
            "Block anonymous readers"
        );
        assert_eq!(
            allows_text(&row("delete", "block", "deny_anonymous", None)),
            "Blocks matching callers from delete."
        );
    }

    #[test]
    fn action_labels_are_capitalized() {
        assert_eq!(action_label("read"), "Read");
        assert_eq!(action_label(""), "");
    }
}
