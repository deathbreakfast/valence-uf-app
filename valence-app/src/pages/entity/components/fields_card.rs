use std::collections::BTreeMap;

use leptos::prelude::*;
use orbital::components::{Body1, Caption1, Card, CardContent, Link, ThemeColor};
use orbital::primitives::*;
use uf_product::primitives::Timestamp;

use crate::components::{FieldTypeDisplay, FieldTypeTypography, ValenceHelpCardHeader};
use crate::policy_words::who_can_read;
use crate::server::SchemaField;

/// "One of: open, in progress, done" for an inline enum type; `None` for other types.
pub(crate) fn enum_type_words(field_type: &str) -> Option<String> {
    let rest = field_type
        .strip_prefix("option<")
        .and_then(|t| t.strip_suffix('>'))
        .unwrap_or(field_type)
        .strip_prefix("enum:")?;
    let variants: Vec<String> = rest
        .split(',')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| v.replace('_', " "))
        .collect();
    Some(format!("One of: {}", variants.join(", ")))
}

/// True for date and datetime types (optional or not).
pub(crate) fn is_time_type(field_type: &str) -> bool {
    let t = field_type.to_ascii_lowercase();
    t.contains("datetime") || t == "date" || t == "option<date>"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_types_read_as_one_of() {
        assert_eq!(
            enum_type_words("enum:open,in_progress,done").as_deref(),
            Some("One of: open, in progress, done")
        );
        assert_eq!(enum_type_words("string"), None);
        assert_eq!(enum_value_words("in_progress"), "In progress");
    }

    #[test]
    fn time_types_are_detected() {
        assert!(is_time_type("datetime"));
        assert!(is_time_type("option<datetime>"));
        assert!(!is_time_type("string"));
    }
}

/// An enum value in words: `in_progress` → `In progress`.
fn enum_value_words(value: &str) -> String {
    let spaced = value.replace('_', " ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => spaced,
    }
}

#[component]
pub fn EntityFieldsCard(
    schema_name: String,
    schema_fields: Vec<SchemaField>,
    record_values: BTreeMap<String, String>,
    #[prop(optional)] hidden_field_policies: BTreeMap<String, String>,
    #[prop(optional)] hidden_fields: Vec<String>,
) -> impl IntoView {
    let rows = schema_fields
        .into_iter()
        .map(|f| {
            let policy = hidden_field_policies.get(&f.name).cloned().or_else(|| {
                hidden_fields
                    .contains(&f.name)
                    .then(|| "default_deny".to_string())
            });
            let value = record_values.get(&f.name).cloned();
            let type_view = match enum_type_words(&f.field_type) {
                Some(words) => view! { <Body1>{words}</Body1> }.into_any(),
                None => view! {
                    <FieldTypeDisplay
                        field_type=f.field_type.clone()
                        field_name=f.name.clone()
                        context_name=schema_name.clone()
                        typography=FieldTypeTypography::Body
                    />
                }
                .into_any(),
            };
            let fk_table = f.fk.as_ref().map(|fk| fk.ref_table.clone());
            let value_view = match (policy, value) {
                (Some(policy), _) => view! {
                    <Flex vertical=true gap=FlexGap::Small>
                        <Body1>"Hidden"</Body1>
                        <Caption1 color=ThemeColor::NeutralForeground3>
                            {format!("{} can read it ({policy}).", who_can_read(&policy))}
                        </Caption1>
                    </Flex>
                }
                .into_any(),
                (None, Some(v)) if !(v == "null" || v.is_empty()) => {
                    if let Some(table) = fk_table {
                        let id = super::strip_record_id_prefix(&v).to_string();
                        let href = valence_backend::valence_entity_path(&table, &id);
                        view! { <Link href=href>{id}</Link> }.into_any()
                    } else if is_time_type(&f.field_type) {
                        view! { <Timestamp value=v /> }.into_any()
                    } else if f.field_type.contains("enum:") {
                        view! { <Body1>{enum_value_words(&v)}</Body1> }.into_any()
                    } else {
                        view! { <Body1>{v}</Body1> }.into_any()
                    }
                }
                (None, _) => view! {
                    <Caption1 color=ThemeColor::NeutralForeground3>"Not set"</Caption1>
                }
                .into_any(),
            };
            view! {
                <TableRow attr:data-testid="valence-entity-field-row">
                    <TableCell><Body1><code>{f.name.clone()}</code></Body1></TableCell>
                    <TableCell>{type_view}</TableCell>
                    <TableCell>{value_view}</TableCell>
                </TableRow>
            }
        })
        .collect_view();

    view! {
        <div id="valence-entity-fields" data-testid="valence-entity-fields-card">
            <Card>
                <ValenceHelpCardHeader
                    title="Fields"
                    description="Values stored on this record."
                />
                <CardContent>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHeaderCell>"Field"</TableHeaderCell>
                                <TableHeaderCell>"Type"</TableHeaderCell>
                                <TableHeaderCell>"Value"</TableHeaderCell>
                            </TableRow>
                        </TableHeader>
                        <TableBody>{rows}</TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
}

/// Fields card with headings in place and skeleton rows, while the record loads.
#[component]
pub fn EntityFieldsCardSkeleton() -> impl IntoView {
    view! {
        <Card>
            <ValenceHelpCardHeader title="Fields" description="Values stored on this record." />
            <CardContent>
                <Skeleton><SkeletonItem width="100%" height="120px" /></Skeleton>
            </CardContent>
        </Card>
    }
}
