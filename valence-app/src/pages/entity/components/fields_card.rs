use std::collections::BTreeMap;

use leptos::prelude::*;
use orbital::components::{Body1, Caption1, Card, CardContent, EmptyState};
use orbital::primitives::*;

use crate::components::field_type::{parse_field_type, ParsedFieldType};
use crate::components::{
    hidden_field_reason, stored_time, FieldTypeDisplay, FieldTypeTypography, ValenceHelpCardHeader,
    ValenceHelpColumnHeader,
};
use crate::server::SchemaField;

/// Whether a field type stores a date and time (`datetime`, `option<datetime>`).
fn is_datetime_type(field_type: &str) -> bool {
    field_type.to_ascii_lowercase().contains("datetime")
}

/// "One of: a, b, c" for an inline enum, else `None`.
fn enum_label(field_type: &str, schema_name: &str, field_name: &str) -> Option<String> {
    match parse_field_type(field_type, schema_name, field_name) {
        ParsedFieldType::InlineEnum { variants, .. } => {
            Some(format!("One of: {}", variants.join(", ")))
        }
        _ => None,
    }
}

#[component]
pub fn EntityFieldsCard(
    schema_name: String,
    schema_fields: Vec<SchemaField>,
    record_values: BTreeMap<String, String>,
    #[prop(optional)] hidden_fields: Vec<String>,
    #[prop(optional)] hidden_field_policies: BTreeMap<String, String>,
) -> impl IntoView {
    let body = if schema_fields.is_empty() {
        view! { <EmptyState message="No fields defined" /> }.into_any()
    } else {
        let rows = schema_fields
            .into_iter()
            .map(|f| {
                let name = f.name.clone();
                let hidden = hidden_fields.contains(&name);
                let value = record_values.get(&name).cloned();
                let type_view = match enum_label(&f.field_type, &schema_name, &name) {
                    Some(label) => view! { <Body1>{label}</Body1> }.into_any(),
                    None => view! {
                        <FieldTypeDisplay
                            field_type=f.field_type.clone()
                            field_name=name.clone()
                            context_name=schema_name.clone()
                            typography=FieldTypeTypography::Body
                        />
                    }
                    .into_any(),
                };
                let value_view = if hidden {
                    let policy = hidden_field_policies
                        .get(&name)
                        .cloned()
                        .unwrap_or_else(|| "default_deny".to_string());
                    view! {
                        <div data-testid="valence-entity-field-hidden">
                            <Body1>"Hidden"</Body1>
                            <Caption1>{hidden_field_reason(&policy)}</Caption1>
                        </div>
                    }
                    .into_any()
                } else {
                    match (value, f.fk.as_ref()) {
                        (None, _) => view! { <Caption1>"—"</Caption1> }.into_any(),
                        (Some(v), _) if v.is_empty() || v == "null" => {
                            view! { <Caption1>"—"</Caption1> }.into_any()
                        }
                        (Some(v), Some(fk)) => {
                            let id = super::strip_record_id_prefix(&v).to_string();
                            let href = valence_backend::valence_entity_path(&fk.ref_table, &id);
                            view! { <Link href=href>{id}</Link> }.into_any()
                        }
                        (Some(v), None) if is_datetime_type(&f.field_type) => {
                            view! { <Timestamp value=stored_time(&v) /> }.into_any()
                        }
                        (Some(v), None) => view! { <Body1>{v}</Body1> }.into_any(),
                    }
                };
                view! {
                    <TableRow attr:data-testid="valence-entity-field-row">
                        <TableCell><Body1>{name}</Body1></TableCell>
                        <TableCell>{type_view}</TableCell>
                        <TableCell>{value_view}</TableCell>
                    </TableRow>
                }
            })
            .collect_view();
        view! {
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHeaderCell><ValenceHelpColumnHeader label="Field" /></TableHeaderCell>
                        <TableHeaderCell><ValenceHelpColumnHeader label="Type" /></TableHeaderCell>
                        <TableHeaderCell><ValenceHelpColumnHeader label="Value" /></TableHeaderCell>
                    </TableRow>
                </TableHeader>
                <TableBody>{rows}</TableBody>
            </Table>
        }
        .into_any()
    };

    view! {
        <div id="valence-entity-fields" data-testid="valence-entity-fields-card" style="width: 100%;">
            <Card>
                <ValenceHelpCardHeader
                    title="Fields"
                    description="Values stored on this record."
                    info=view! {
                        <Caption1>
                            "A hidden field names the read policy that hides it from you."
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
    use super::{enum_label, is_datetime_type};

    #[test]
    fn datetime_types_detected() {
        assert!(is_datetime_type("datetime"));
        assert!(is_datetime_type("option<datetime>"));
        assert!(!is_datetime_type("string"));
    }

    #[test]
    fn inline_enum_reads_in_words() {
        assert_eq!(
            enum_label("enum:open,in progress,done", "todo", "status").as_deref(),
            Some("One of: open, in progress, done")
        );
        assert_eq!(enum_label("string", "todo", "title"), None);
    }
}
