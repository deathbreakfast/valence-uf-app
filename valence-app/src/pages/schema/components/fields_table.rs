use leptos::prelude::*;
use leptos_router::components::A;
use orbital::components::{Body1, Caption1, Card, CardContent, ThemeColor};
use orbital::primitives::*;

use crate::components::{FieldTypeDisplay, FieldTypeTypography, ValenceHelpCardHeader};
use crate::server::SchemaField;

/// Badges for a field's flags, in the order the page shows them.
pub(crate) fn field_flags(f: &SchemaField) -> Vec<&'static str> {
    let mut flags = Vec::new();
    if f.primary {
        flags.push("Primary key");
    }
    if f.indexed {
        flags.push("Indexed");
    }
    if f.unique {
        flags.push("Unique");
    }
    if f.nullable && !f.primary {
        flags.push("Optional");
    }
    flags
}

#[component]
pub fn FieldsTable(schema_name: String, fields: Vec<SchemaField>) -> impl IntoView {
    let rows = fields
        .into_iter()
        .map(|f| {
            let flags = field_flags(&f)
                .into_iter()
                .map(|flag| view! { <Badge appearance=BadgeAppearance::Outline>{flag}</Badge> })
                .collect_view();
            let from_trait = f.trait_source.clone().map(|t| {
                let href = valence_backend::valence_trait_path(&t);
                view! {
                    <Caption1 color=ThemeColor::NeutralForeground3>
                        "from " <A href=href>{t}</A>
                    </Caption1>
                }
            });
            let points_to = f.fk.clone().map(|fk| {
                let href = valence_backend::valence_schema_path(&fk.ref_table);
                view! {
                    <Caption1 color=ThemeColor::NeutralForeground3>
                        "points to " <A href=href>{fk.ref_table}</A>
                    </Caption1>
                }
            });
            let (name, type_name, context) = (f.name.clone(), f.name.clone(), schema_name.clone());
            let field_type = f.field_type.clone();
            view! {
                <TableRow attr:data-testid="valence-schema-field-row">
                    <TableCell>
                        <Flex vertical=true gap=FlexGap::Small>
                            <Body1><code>{name}</code></Body1>
                            {from_trait}
                        </Flex>
                    </TableCell>
                    <TableCell>
                        <Flex vertical=true gap=FlexGap::Small>
                            <FieldTypeDisplay
                                field_type=field_type
                                field_name=type_name
                                context_name=context
                                typography=FieldTypeTypography::Body
                            />
                            {points_to}
                        </Flex>
                    </TableCell>
                    <TableCell>
                        <div data-testid="valence-schema-field-flags">
                            <Flex wrap=FlexWrap::Wrap gap=FlexGap::Small>{flags}</Flex>
                        </div>
                    </TableCell>
                </TableRow>
            }
        })
        .collect_view();

    view! {
        <div id="valence-schema-fields" data-testid="valence-schema-fields-table-card">
            <Card>
                <ValenceHelpCardHeader
                    title="Fields"
                    description="Columns stored for each record in this schema."
                    info=view! {
                        <Caption1>
                            "Optional fields can be empty. Indexed fields are faster to search. Unique fields can't repeat across records."
                        </Caption1>
                    }.into_any()
                />
                <CardContent>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHeaderCell>"Field"</TableHeaderCell>
                                <TableHeaderCell>"Type"</TableHeaderCell>
                                <TableHeaderCell>"Flags"</TableHeaderCell>
                            </TableRow>
                        </TableHeader>
                        <TableBody>{rows}</TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(primary: bool, indexed: bool, unique: bool, nullable: bool) -> SchemaField {
        SchemaField {
            name: "f".into(),
            field_type: "string".into(),
            primary,
            nullable,
            indexed,
            unique,
            default: None,
            fk: None,
            trait_source: None,
        }
    }

    #[test]
    fn flags_list_in_order() {
        assert_eq!(
            field_flags(&field(true, false, true, false)),
            vec!["Primary key", "Unique"]
        );
        assert_eq!(
            field_flags(&field(false, true, false, true)),
            vec!["Indexed", "Optional"]
        );
        assert!(field_flags(&field(false, false, false, false)).is_empty());
    }
}
