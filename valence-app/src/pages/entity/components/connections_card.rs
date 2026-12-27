use std::collections::BTreeMap;

use leptos::prelude::*;
use orbital::components::{Card, CardContent, EmptyState};
use orbital::primitives::*;

use super::connection_row::{ConnectionRow, InverseConnectionRow};
use crate::components::ValenceHelpCardHeader;
use crate::server::{InverseConnectionData, SchemaConnection};

#[component]
pub fn EntityConnectionsCard(
    schema_name: String,
    schema_connections: Vec<SchemaConnection>,
    /// Related ids per connection field, one per related record.
    links: BTreeMap<String, Vec<String>>,
    #[prop(optional)] hidden_field_policies: BTreeMap<String, String>,
    #[prop(optional)] inverse_connections: Vec<InverseConnectionData>,
) -> impl IntoView {
    let empty = schema_connections.is_empty() && inverse_connections.is_empty();
    let outgoing = schema_connections
        .into_iter()
        .map(|c| {
            let ids = links.get(&c.from_field).cloned().unwrap_or_default();
            let hidden_by = hidden_field_policies.get(&c.from_field).cloned();
            view! {
                <ConnectionRow
                    schema_name=schema_name.clone()
                    connection=c
                    ids=ids
                    hidden_by=hidden_by
                />
            }
        })
        .collect_view();
    let incoming = inverse_connections
        .into_iter()
        .map(|inv| view! { <InverseConnectionRow inv=inv /> })
        .collect_view();

    view! {
        <div id="valence-entity-connections" data-testid="valence-entity-connections-card">
            <Card>
                <ValenceHelpCardHeader
                    title="Connections"
                    description="Links to and from other records."
                />
                <CardContent>
                    {if empty {
                        view! { <EmptyState message="No connections" /> }.into_any()
                    } else {
                        view! {
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHeaderCell>"Field"</TableHeaderCell>
                                        <TableHeaderCell>"Points to"</TableHeaderCell>
                                        <TableHeaderCell>"On delete"</TableHeaderCell>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>{outgoing}{incoming}</TableBody>
                            </Table>
                        }
                        .into_any()
                    }}
                </CardContent>
            </Card>
        </div>
    }
}
