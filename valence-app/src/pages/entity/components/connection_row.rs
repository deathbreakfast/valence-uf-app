use leptos::prelude::*;
use orbital::components::{Body1, Caption1, Link, Tag, ThemeColor};
use orbital::primitives::*;

use crate::components::help::{on_delete_detail, OnDeleteContext};
use crate::server::{InverseConnectionData, SchemaConnection};

/// Split a stored link into `(table, id)`: `tag:tg_ops` → `("tag", "tg_ops")`, a bare id
/// uses `default_table`.
pub(crate) fn link_target(value: &str, default_table: &str) -> (String, String) {
    match value.split_once(':') {
        Some((table, id)) if !table.is_empty() && !id.is_empty() => {
            (table.to_string(), id.to_string())
        }
        _ => (default_table.to_string(), value.to_string()),
    }
}

/// One Link per related record, as Tags in a wrapping Flex.
#[component]
pub fn RecordLinks(ids: Vec<String>, default_table: String) -> impl IntoView {
    let links = ids
        .into_iter()
        .map(|value| {
            let (table, id) = link_target(&value, &default_table);
            let href = valence_backend::valence_entity_path(&table, &id);
            view! {
                <span data-testid="valence-entity-connection-link">
                    <Link href=href><Tag>{id}</Tag></Link>
                </span>
            }
        })
        .collect_view();
    view! { <Flex wrap=FlexWrap::Wrap gap=FlexGap::Small>{links}</Flex> }
}

/// A connection from this record: Field, Points to, On delete.
#[component]
pub fn ConnectionRow(
    schema_name: String,
    connection: SchemaConnection,
    /// Related ids, one per record; empty when nothing is linked.
    ids: Vec<String>,
    /// The read policy hiding this field from the viewer, if any.
    hidden_by: Option<String>,
) -> impl IntoView {
    let detail = on_delete_detail(&OnDeleteContext {
        schema_name: &schema_name,
        from_field: &connection.from_field,
        to_table: &connection.to_table,
        label: &connection.label,
        cardinality: &connection.cardinality,
        on_delete: &connection.on_delete,
    });
    let points_to = match hidden_by {
        Some(policy) => view! {
            <Caption1 color=ThemeColor::NeutralForeground3>
                {format!("Hidden ({policy})")}
            </Caption1>
        }
        .into_any(),
        None if ids.is_empty() => view! {
            <Caption1 color=ThemeColor::NeutralForeground3>"None"</Caption1>
        }
        .into_any(),
        None => {
            view! { <RecordLinks ids=ids default_table=connection.to_table.clone() /> }.into_any()
        }
    };
    view! {
        <TableRow attr:data-testid="valence-entity-connection-row">
            <TableCell><Body1><code>{connection.from_field.clone()}</code></Body1></TableCell>
            <TableCell>{points_to}</TableCell>
            <TableCell><Caption1>{detail}</Caption1></TableCell>
        </TableRow>
    }
}

/// Records in another schema that point at this one.
#[component]
pub fn InverseConnectionRow(inv: InverseConnectionData) -> impl IntoView {
    let field = format!("{}.{}", inv.from_table, inv.from_field);
    let points = if inv.privacy_restricted {
        view! {
            <Caption1 color=ThemeColor::NeutralForeground3>
                "Their read policy hides them from you."
            </Caption1>
        }
        .into_any()
    } else if inv.referencing_ids.is_empty() {
        view! { <Caption1 color=ThemeColor::NeutralForeground3>"None"</Caption1> }.into_any()
    } else {
        view! { <RecordLinks ids=inv.referencing_ids.clone() default_table=inv.from_table.clone() /> }
            .into_any()
    };
    view! {
        <TableRow attr:data-testid="valence-entity-inverse-connection-row">
            <TableCell><Body1><code>{field}</code></Body1></TableCell>
            <TableCell>{points}</TableCell>
            <TableCell><Caption1>{format!("Points here: {}", inv.label)}</Caption1></TableCell>
        </TableRow>
    }
}

#[cfg(test)]
mod tests {
    use super::link_target;

    #[test]
    fn link_targets_split_table_and_id() {
        assert_eq!(
            link_target("tag:tg_ops", "x"),
            ("tag".into(), "tg_ops".into())
        );
        assert_eq!(
            link_target("tg_ops", "tag"),
            ("tag".into(), "tg_ops".into())
        );
        assert_eq!(link_target(":x", "tag"), ("tag".into(), ":x".into()));
    }
}
