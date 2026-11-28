use std::collections::BTreeMap;

use leptos::prelude::*;
use orbital::components::{Caption1, Card, CardContent, EmptyState};
use orbital::primitives::*;

use super::connection_row::{ConnectionRow, InverseConnectionRow};
use crate::components::{ValenceHelpCardHeader, ValenceHelpColumnHeader};
use crate::server::{InverseConnectionData, SchemaConnection};

/// Related ids for a connection field: list values item by item, else the single value.
fn related_ids(
    field: &str,
    values: &BTreeMap<String, String>,
    lists: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    if let Some(items) = lists.get(field) {
        return items.iter().filter(|s| !s.is_empty()).cloned().collect();
    }
    values
        .get(field)
        .filter(|v| !v.is_empty() && v.as_str() != "null")
        .map(|v| vec![v.clone()])
        .unwrap_or_default()
}

#[component]
pub fn EntityConnectionsCard(
    schema_name: String,
    schema_connections: Vec<SchemaConnection>,
    record_values: BTreeMap<String, String>,
    #[prop(optional)] record_lists: BTreeMap<String, Vec<String>>,
    #[prop(optional)] hidden_fields: Vec<String>,
    #[prop(optional)] inverse_connections: Vec<InverseConnectionData>,
) -> impl IntoView {
    let body = if schema_connections.is_empty() && inverse_connections.is_empty() {
        view! { <EmptyState message="No connections" /> }.into_any()
    } else {
        let outgoing = schema_connections
            .into_iter()
            .map(|c| {
                let hidden = hidden_fields.contains(&c.from_field);
                let ids = related_ids(&c.from_field, &record_values, &record_lists);
                view! {
                    <ConnectionRow
                        schema_name=schema_name.clone()
                        connection=c
                        ids=ids
                        hidden=hidden
                    />
                }
            })
            .collect_view();
        let inbound = inverse_connections
            .into_iter()
            .map(|inv| view! { <InverseConnectionRow inv=inv /> })
            .collect_view();
        view! {
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHeaderCell><ValenceHelpColumnHeader label="Field" /></TableHeaderCell>
                        <TableHeaderCell><ValenceHelpColumnHeader label="Points to" /></TableHeaderCell>
                        <TableHeaderCell><ValenceHelpColumnHeader label="On delete" /></TableHeaderCell>
                    </TableRow>
                </TableHeader>
                <TableBody>{outgoing}{inbound}</TableBody>
            </Table>
        }
        .into_any()
    };

    view! {
        <div id="valence-entity-connections" data-testid="valence-entity-connections-card" style="width: 100%;">
            <Card>
                <ValenceHelpCardHeader
                    title="Connections"
                    description="Links to and from other records."
                    info=view! {
                        <Caption1>
                            "Each related record is its own link. Rows named schema.field are records in another schema that point here."
                        </Caption1>
                    }.into_any()
                />
                <CardContent>{body}</CardContent>
            </Card>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::related_ids;
    use std::collections::BTreeMap;

    #[test]
    fn list_values_give_one_id_each() {
        let lists = BTreeMap::from([(
            "tags".to_string(),
            vec!["tag:tg_events".to_string(), "tag:tg_q2".to_string()],
        )]);
        let values = BTreeMap::from([("tags".to_string(), "tag:tg_events, tag:tg_q2".to_string())]);
        assert_eq!(
            related_ids("tags", &values, &lists),
            vec!["tag:tg_events".to_string(), "tag:tg_q2".to_string()]
        );
    }

    #[test]
    fn single_value_and_empty_values() {
        let values = BTreeMap::from([
            ("owner".to_string(), "user:u_1".to_string()),
            ("parent".to_string(), "null".to_string()),
        ]);
        let lists = BTreeMap::new();
        assert_eq!(
            related_ids("owner", &values, &lists),
            vec!["user:u_1".to_string()]
        );
        assert!(related_ids("parent", &values, &lists).is_empty());
        assert!(related_ids("missing", &values, &lists).is_empty());
    }
}
