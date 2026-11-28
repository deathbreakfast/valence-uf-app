use leptos::prelude::*;
use orbital::components::{Body1, Caption1, Card, CardContent, EmptyState};
use orbital::primitives::*;

use crate::components::{
    FieldTypeDisplay, FieldTypeTypography, ValenceHelpCardHeader, ValenceHelpColumnHeader,
};
use crate::server::SchemaField;

/// Flag badges for a field, in display order.
fn field_flags(f: &SchemaField) -> Vec<&'static str> {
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
    let body = if fields.is_empty() {
        view! { <EmptyState message="No fields defined" /> }.into_any()
    } else {
        let rows = fields
            .into_iter()
            .map(|f| {
                let flags = field_flags(&f)
                    .into_iter()
                    .map(|flag| {
                        view! {
                            <span data-testid="valence-schema-field-flag">
                                <Badge appearance=BadgeAppearance::Tint>{flag}</Badge>
                            </span>
                        }
                    })
                    .collect_view();
                let from_trait = f.trait_source.clone().map(|trait_name| {
                    let href = valence_backend::valence_trait_path(&trait_name);
                    view! {
                        <Caption1>"from " <Link href=href inline=true>{trait_name}</Link></Caption1>
                    }
                });
                let fk = f.fk.clone().map(|fk| {
                    let href = valence_backend::valence_schema_path(&fk.ref_table);
                    view! { <Caption1>"→ " <Link href=href inline=true>{fk.ref_table}</Link></Caption1> }
                });
                let name = f.name.clone();
                let context_name = schema_name.clone();
                view! {
                    <TableRow attr:data-testid="valence-schema-field-row">
                        <TableCell>
                            <Body1>{name}</Body1>
                            {from_trait}
                        </TableCell>
                        <TableCell>
                            <FieldTypeDisplay
                                field_type=f.field_type
                                field_name=f.name
                                context_name=context_name
                                typography=FieldTypeTypography::Body
                            />
                            {fk}
                        </TableCell>
                        <TableCell>
                            <Flex gap=FlexGap::Small wrap=FlexWrap::Wrap>{flags}</Flex>
                        </TableCell>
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
                        <TableHeaderCell><ValenceHelpColumnHeader label="Flags" /></TableHeaderCell>
                    </TableRow>
                </TableHeader>
                <TableBody>{rows}</TableBody>
            </Table>
        }
        .into_any()
    };

    view! {
        <div id="valence-schema-fields" data-testid="valence-schema-fields-table-card" style="width: 100%;">
            <Card>
                <ValenceHelpCardHeader
                    title="Fields"
                    description="Values stored for each record in this table."
                    info=view! {
                        <Caption1>
                            "Optional fields can be empty. Indexed fields are faster to search. Unique fields can't repeat across records. \"from\" names the trait that adds a field."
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
    use super::field_flags;
    use crate::server::SchemaField;

    fn field(primary: bool, nullable: bool, indexed: bool, unique: bool) -> SchemaField {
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
    fn flags_in_order() {
        assert_eq!(
            field_flags(&field(true, false, true, true)),
            vec!["Primary key", "Indexed", "Unique"]
        );
        assert_eq!(
            field_flags(&field(false, true, false, false)),
            vec!["Optional"]
        );
        assert!(field_flags(&field(false, false, false, false)).is_empty());
    }
}
