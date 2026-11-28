use leptos::prelude::*;
use orbital::components::{Body1, Caption1};
use orbital::primitives::*;

use crate::components::help::{on_delete_summary, OnDeleteContext};
use crate::server::{InverseConnectionData, SchemaConnection};

/// `(table, id)` for a stored link value: `table:id`, else `default_table` and the bare id.
fn link_target(value: &str, default_table: &str) -> (String, String) {
    match value.split_once(':') {
        Some((table, id)) if !table.is_empty() && !id.is_empty() => {
            (table.to_string(), id.to_string())
        }
        _ => (
            default_table.to_string(),
            super::strip_record_id_prefix(value).to_string(),
        ),
    }
}

/// One Link per related record, wrapping onto new lines.
#[component]
fn RecordLinks(table: String, ids: Vec<String>, #[prop(optional)] disabled: bool) -> impl IntoView {
    if ids.is_empty() {
        return view! { <Caption1>"None"</Caption1> }.into_any();
    }
    let links = ids
        .into_iter()
        .map(|value| {
            let (table, id) = link_target(&value, &table);
            let href = valence_backend::valence_entity_path(&table, &id);
            view! {
                <span data-testid="valence-entity-connection-link">
                    <Link href=href disabled=disabled>{id}</Link>
                </span>
            }
        })
        .collect_view();
    view! {
        <Flex gap=FlexGap::Small wrap=FlexWrap::Wrap align=FlexAlign::Center>{links}</Flex>
    }
    .into_any()
}

/// Outgoing connection: the field, one link per record it points to, and what
/// deleting does.
#[component]
pub fn ConnectionRow(
    schema_name: String,
    connection: SchemaConnection,
    /// Related ids, one per record. Empty when nothing is linked.
    ids: Vec<String>,
    hidden: bool,
) -> impl IntoView {
    let on_delete = on_delete_summary(&OnDeleteContext {
        schema_name: &schema_name,
        from_field: &connection.from_field,
        to_table: &connection.to_table,
        label: &connection.label,
        cardinality: &connection.cardinality,
        on_delete: &connection.on_delete,
    });
    let points_to = if hidden {
        view! { <Body1>"Hidden"</Body1> }.into_any()
    } else {
        view! { <RecordLinks table=connection.to_table.clone() ids=ids /> }.into_any()
    };
    view! {
        <TableRow attr:data-testid="valence-entity-connection-row">
            <TableCell><Body1>{connection.from_field.clone()}</Body1></TableCell>
            <TableCell>{points_to}</TableCell>
            <TableCell><Caption1>{on_delete}</Caption1></TableCell>
        </TableRow>
    }
}

/// Inbound connection: records in another schema that point here.
#[component]
pub fn InverseConnectionRow(inv: InverseConnectionData) -> impl IntoView {
    let field = format!("{}.{}", inv.from_table, inv.from_field);
    view! {
        <TableRow attr:data-testid="valence-entity-inverse-connection-row">
            <TableCell><Body1>{field}</Body1></TableCell>
            <TableCell>
                <RecordLinks
                    table=inv.from_table
                    ids=inv.referencing_ids
                    disabled=inv.privacy_restricted
                />
            </TableCell>
            <TableCell><Caption1>{inv.label}</Caption1></TableCell>
        </TableRow>
    }
}

#[cfg(test)]
mod tests {
    use super::link_target;

    #[test]
    fn link_target_reads_table_prefix() {
        assert_eq!(
            link_target("tag:tg_q2", "tag"),
            ("tag".into(), "tg_q2".into())
        );
        assert_eq!(link_target("tg_q2", "tag"), ("tag".into(), "tg_q2".into()));
    }
}
