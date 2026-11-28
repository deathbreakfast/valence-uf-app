mod components;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use orbital::components::{
    Body1, Caption1, Card, CardContent, ContentContainer, EmptyState, EmptyStateCallToAction,
    Stack, StackConfig, EMPTYSTATE_LOCK_ILLUSTRATION,
};
use orbital::primitives::*;
use turf::inline_style_sheet_values;

use crate::components::{read_denial_clause, ValenceHelpCardHeader};
use crate::pages::entity::components::top_bar::record_title;
use crate::pages::entity::components::*;
use crate::server::{
    get_entity_privacy_evaluation, get_entity_view, EntityHiddenView, EntityPrivacyEvalCardData,
    EntityRecord, EntityView, EntityViewResult,
};

const SECTION_GAP: FlexGap = FlexGap::Size(24);

#[component]
pub fn ValenceEntityPage() -> impl IntoView {
    let params = use_params_map();
    let schema_name = Memo::new(move |_| {
        params
            .get()
            .get("schema_name")
            .map(|s| s.to_string())
            .unwrap_or_default()
    });
    let entity_id = Memo::new(move |_| {
        params
            .get()
            .get("entity_id")
            .map(|s| s.to_string())
            .unwrap_or_default()
    });

    let entity_res = Resource::new(
        move || (schema_name.get(), entity_id.get()),
        |(schema_name, entity_id)| async move {
            if schema_name.is_empty() || entity_id.is_empty() {
                return Ok(EntityViewResult::Missing {
                    schema: schema_name,
                    id: entity_id,
                });
            }
            get_entity_view(schema_name, entity_id).await
        },
    );

    let privacy_eval_res = Resource::new(
        move || (schema_name.get(), entity_id.get()),
        |(schema_name, entity_id)| async move {
            if schema_name.is_empty() || entity_id.is_empty() {
                return Ok(EntityPrivacyEvalCardData {
                    rows: vec![],
                    viewer_label: String::new(),
                });
            }
            get_entity_privacy_evaluation(schema_name, entity_id).await
        },
    );

    view! {
        <ContentContainer data_testid="valence-entity-page">
            <Suspense fallback=move || view! {
                <EntitySkeleton schema_name=schema_name.get_untracked() entity_id=entity_id.get_untracked() />
            }>
                {move || match entity_res.get() {
                    Some(Ok(EntityViewResult::Found(entity))) => view! {
                        <EntityFound entity=*entity privacy_eval_res=privacy_eval_res />
                    }.into_any(),
                    Some(Ok(EntityViewResult::Hidden(hidden))) => view! {
                        <EntityHidden hidden=hidden />
                    }.into_any(),
                    Some(Ok(EntityViewResult::Missing { schema, id })) => view! {
                        <EntityMissing schema_name=schema entity_id=id />
                    }.into_any(),
                    Some(Err(err)) => view! {
                        <MessageBar intent=MessageBarIntent::Error>
                            {format!("Failed to load record: {err}")}
                        </MessageBar>
                    }.into_any(),
                    None => view! {
                        <EntitySkeleton schema_name=schema_name.get_untracked() entity_id=entity_id.get_untracked() />
                    }.into_any(),
                }}
            </Suspense>
        </ContentContainer>
    }
}

/// Two-column page grid that stacks below 980px.
#[component]
fn EntityGrid(main: AnyView, aside: AnyView) -> impl IntoView {
    let (style_sheet, class_names) = inline_style_sheet_values! {
        .PageGrid {
            width: 100%;
        }

        @media (width < 980px) {
            .PageGrid {
                grid-template-columns: 1fr !important;
            }
        }

        .MainColumn {
            min-width: 0;
        }

        .AsideColumn {
            min-width: 0;
        }

        @media (width >= 980px) {
            .MainColumn {
                grid-column: 1;
                grid-row: 1;
            }

            .AsideColumn {
                grid-column: 2;
                grid-row: 1;
            }
        }
    };

    view! {
        <style>{style_sheet}</style>
        <Grid config=GridConfig::with_gaps(2, 24, 24) class=class_names.page_grid>
            <GridItem class=class_names.aside_column>
                <Stack config=StackConfig::vertical(SECTION_GAP)>{aside}</Stack>
            </GridItem>
            <GridItem class=class_names.main_column>
                <Stack config=StackConfig::vertical(SECTION_GAP)>{main}</Stack>
            </GridItem>
        </Grid>
    }
}

#[component]
fn EntityFound(
    entity: EntityView,
    privacy_eval_res: Resource<Result<EntityPrivacyEvalCardData, ServerFnError>>,
) -> impl IntoView {
    let schema = entity.schema;
    let record = entity.record;
    let schema_name = schema.name.clone();
    let title = record_title(&record.values, &record.id);

    let aside = view! {
        <EntityOwnerCard owner=entity.owner />
        <EntityQuickActionsCard schema_name=schema_name.clone() record=record.clone() />
        <EntityDeletionsCard deletions=entity.deletions />
    }
    .into_any();

    let main = view! {
        <EntityFieldsCard
            schema_name=schema_name.clone()
            schema_fields=schema.fields.clone()
            record_values=record.values.clone()
            hidden_fields=entity.hidden_fields.clone()
            hidden_field_policies=entity.hidden_field_policies
        />
        <EntityConnectionsCard
            schema_name=schema_name.clone()
            schema_connections=schema.connections.clone()
            record_values=record.values.clone()
            record_lists=record.lists.clone()
            hidden_fields=entity.hidden_fields
            inverse_connections=entity.inverse_connections
        />
        {move || match privacy_eval_res.get() {
            Some(Ok(data)) => view! { <EntityPrivacyEvalCard data=data /> }.into_any(),
            Some(Err(err)) => view! {
                <MessageBar intent=MessageBarIntent::Error>
                    {format!("Failed to load privacy evaluation: {err}")}
                </MessageBar>
            }.into_any(),
            None => view! { <CardSkeleton title="Privacy Evaluation" /> }.into_any(),
        }}
        <EntityItersCard schema_name=schema_name.clone() entity_id=record.id.clone() />
    }
    .into_any();

    view! {
        <Stack config=StackConfig::vertical(SECTION_GAP)>
            <EntityTopBar
                schema_name=schema_name.clone()
                record_id=record.id.clone()
                title=title
                show_purpose=true
            />
            <EntityGrid main=main aside=aside />
        </Stack>
    }
}

/// The sentence under "You can't read this record".
fn hidden_sentence(schema: &str, policy: &str) -> String {
    format!(
        "This {schema} exists. Its read policy, {policy}, {}, and ValenceAdmin doesn't change that. What you can still see is listed below.",
        read_denial_clause(policy)
    )
}

#[component]
fn EntityHidden(hidden: EntityHiddenView) -> impl IntoView {
    let schema_href = valence_backend::valence_schema_path(&hidden.schema);
    let back_label = format!("Back to {}", hidden.schema);
    let sentence = hidden_sentence(&hidden.schema, &hidden.policy);
    let back_href = schema_href.clone();
    let schema = hidden.schema.clone();
    let quick_record = EntityRecord {
        id: hidden.id.clone(),
        values: Default::default(),
        lists: Default::default(),
    };

    let owner_fact = match (hidden.owner.map(|o| o.name), hidden.owner_path) {
        (Some(name), Some(path)) => view! { <Link href=path>{name}</Link> }.into_any(),
        (Some(name), None) => view! { <Body1>{name}</Body1> }.into_any(),
        (None, _) => view! { <Body1>"Owner hidden"</Body1> }.into_any(),
    };
    let created_fact = match hidden.created_at_ms {
        Some(ms) => view! { <Timestamp value=TimestampValue::UnixMillis(ms) /> }.into_any(),
        None => view! { <Caption1>"Not recorded in the id"</Caption1> }.into_any(),
    };

    let main = view! {
        <div data-testid="valence-entity-hidden">
            <Card>
                <CardContent>
                    <EmptyState
                        message="You can't read this record"
                        illustration_src=EMPTYSTATE_LOCK_ILLUSTRATION
                    >
                        <EmptyStateCallToAction slot:call_to_action>
                            <Stack config=StackConfig::vertical(FlexGap::Size(12))>
                                <span data-testid="valence-entity-hidden-reason">
                                    <Body1>{sentence}</Body1>
                                </span>
                                <A href=back_href>
                                    <Button appearance=ButtonAppearance::Secondary>{back_label}</Button>
                                </A>
                            </Stack>
                        </EmptyStateCallToAction>
                    </EmptyState>
                </CardContent>
            </Card>
        </div>
        <div data-testid="valence-entity-visible-facts">
            <Card>
                <ValenceHelpCardHeader
                    title="What you can see"
                    description="Facts about this record that don't need its read policy."
                />
                <CardContent>
                    <Table>
                        <TableBody>
                            <TableRow>
                                <TableCell><Body1>"Schema"</Body1></TableCell>
                                <TableCell><Link href=schema_href>{schema}</Link></TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><Body1>"Owner"</Body1></TableCell>
                                <TableCell><span data-testid="valence-entity-hidden-owner">{owner_fact}</span></TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell><Body1>"Created"</Body1></TableCell>
                                <TableCell>{created_fact}</TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
    .into_any();

    let aside = view! {
        <EntityQuickActionsCard schema_name=hidden.schema.clone() record=quick_record />
        <EntityDeletionsCard deletions=hidden.deletions />
    }
    .into_any();

    view! {
        <Stack config=StackConfig::vertical(SECTION_GAP)>
            <EntityTopBar schema_name=hidden.schema.clone() record_id=hidden.id.clone() title=hidden.id.clone() />
            <EntityGrid main=main aside=aside />
        </Stack>
    }
}

#[component]
fn EntityMissing(schema_name: String, entity_id: String) -> impl IntoView {
    let schema_href = valence_backend::valence_schema_path(&schema_name);
    let description = format!(
        "Nothing in {schema_name} has the id {entity_id}. It may have been deleted, or the id may be mistyped. Deleted records show in Deletions."
    );
    let back_label = format!("Back to {schema_name}");

    view! {
        <Stack config=StackConfig::vertical(SECTION_GAP)>
            <EntityTopBar schema_name=schema_name.clone() record_id=entity_id.clone() title=entity_id.clone() />
            <div data-testid="valence-entity-missing">
                <Card>
                    <CardContent>
                        <EmptyState message="No record with this id">
                            <EmptyStateCallToAction slot:call_to_action>
                                <Stack config=StackConfig::vertical(FlexGap::Size(12))>
                                    <span data-testid="valence-entity-missing-reason">
                                        <Body1>{description}</Body1>
                                    </span>
                                    <Flex gap=FlexGap::Small wrap=FlexWrap::Wrap justify=FlexJustify::Center>
                                        <A href=schema_href>
                                            <Button appearance=ButtonAppearance::Secondary>{back_label}</Button>
                                        </A>
                                        <A href="/valence/deletions">
                                            <Button appearance=ButtonAppearance::Subtle>"Search Deletions"</Button>
                                        </A>
                                    </Flex>
                                </Stack>
                            </EmptyStateCallToAction>
                        </EmptyState>
                    </CardContent>
                </Card>
            </div>
        </Stack>
    }
}

/// A card with its heading in place and shimmer lines for the body.
#[component]
fn CardSkeleton(title: &'static str) -> impl IntoView {
    view! {
        <Card>
            <ValenceHelpCardHeader title=title description="Loading…" />
            <CardContent>
                <Skeleton>
                    <Stack config=StackConfig::vertical(FlexGap::Size(8))>
                        <SkeletonItem width="80%" height="16px" />
                        <SkeletonItem width="60%" height="16px" />
                        <SkeletonItem width="70%" height="16px" />
                    </Stack>
                </Skeleton>
            </CardContent>
        </Card>
    }
}

#[component]
fn EntitySkeleton(schema_name: String, entity_id: String) -> impl IntoView {
    let main = view! {
        <CardSkeleton title="Fields" />
        <CardSkeleton title="Connections" />
        <CardSkeleton title="Privacy Evaluation" />
    }
    .into_any();
    let aside = view! {
        <CardSkeleton title="Owner" />
        <CardSkeleton title="Quick actions" />
        <CardSkeleton title="Deletions" />
    }
    .into_any();
    view! {
        <div data-testid="valence-entity-skeleton">
            <Stack config=StackConfig::vertical(SECTION_GAP)>
                <EntityTopBar schema_name=schema_name record_id=entity_id.clone() title=entity_id />
                <EntityGrid main=main aside=aside />
            </Stack>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::hidden_sentence;

    #[test]
    fn hidden_sentence_names_the_policy() {
        assert_eq!(
            hidden_sentence("todo", "allow_owner"),
            "This todo exists. Its read policy, allow_owner, lets only its owner read it, and ValenceAdmin doesn't change that. What you can still see is listed below."
        );
    }
}
