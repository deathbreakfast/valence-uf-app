mod components;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use orbital::components::{
    AutoGrid, Body1, Caption1, Card, CardContent, CardHeader, ContentContainer, EmptyState,
    Persona, PersonaConfig, PersonaSecondaryText, Subtitle2, ThemeColor, Title3,
};
use orbital::primitives::*;
use turf::inline_style_sheet_values;
use uf_product::primitives::Timestamp;

use crate::pages::entity::components::*;
use crate::policy_words::hidden_record_sentence;
use crate::server::{
    get_entity_privacy_evaluation, get_entity_view, EntityPrivacyEvalCardData, EntityRecord,
    EntityView, EntityViewResult, HiddenRecord,
};

/// The declared use every record page is shown under (the purpose's lead sentence).
const SHOWN_UNDER_USE: &str = "Show a record on its detail page";

/// Fields that name a record, tried in order for its title.
const TITLE_FIELDS: &[&str] = &["title", "name", "display_name", "label", "subject"];

/// The record's title: its first readable title-like field, else its id.
pub(crate) fn record_title(view: &EntityView) -> String {
    TITLE_FIELDS
        .iter()
        .filter(|f| !view.hidden_fields.iter().any(|h| h == *f))
        .find_map(|f| {
            view.record
                .values
                .get(*f)
                .map(|v| v.trim())
                .filter(|v| !v.is_empty() && *v != "null")
                .map(str::to_string)
        })
        .unwrap_or_else(|| view.record.id.clone())
}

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
                return Ok(EntityViewResult::Missing { schema_name });
            }
            get_entity_view(schema_name, entity_id).await
        },
    );

    view! {
        <ContentContainer data_testid="valence-entity-page">
            <Suspense fallback=move || view! {
                <EntityPageSkeleton schema_name=schema_name.get_untracked() />
            }>
                {move || entity_res.get().map(|result| match result {
                    Ok(EntityViewResult::Found(view)) => view! {
                        <EntityFoundView view=*view />
                    }
                    .into_any(),
                    Ok(EntityViewResult::Hidden(hidden)) => view! {
                        <EntityHiddenView hidden=hidden />
                    }
                    .into_any(),
                    Ok(EntityViewResult::Missing { schema_name }) => view! {
                        <EntityMissingView schema_name=schema_name entity_id=entity_id.get_untracked() />
                    }
                    .into_any(),
                    Err(err) => view! {
                        <Flex vertical=true gap=FlexGap::Large>
                            <EntityTopBar schema_name=schema_name.get_untracked() current=Some(entity_id.get_untracked()) />
                            <MessageBar intent=MessageBarIntent::Error>
                                {format!("Failed to load record: {err}")}
                            </MessageBar>
                        </Flex>
                    }
                    .into_any(),
                })}
            </Suspense>
        </ContentContainer>
    }
}

/// Two-column record layout: main cards left, owner and actions right (stacked on phones).
fn page_grid_styles() -> (String, PageGridClasses) {
    let (style_sheet, class_names) = inline_style_sheet_values! {
        .PageGrid { width: 100%; }
        @media (width < 980px) {
            .PageGrid { grid-template-columns: 1fr !important; }
        }
        .MainColumn { min-width: 0; }
        .AsideColumn { min-width: 0; }
        @media (width >= 980px) {
            .MainColumn { grid-column: 1; grid-row: 1; }
            .AsideColumn { grid-column: 2; grid-row: 1; }
        }
    };
    (
        style_sheet.to_string(),
        PageGridClasses {
            page_grid: class_names.page_grid.to_string(),
            main_column: class_names.main_column.to_string(),
            aside_column: class_names.aside_column.to_string(),
        },
    )
}

struct PageGridClasses {
    page_grid: String,
    main_column: String,
    aside_column: String,
}

/// Loading state: the crumbs and card headings in place, data slots as skeletons.
#[component]
fn EntityPageSkeleton(schema_name: String) -> impl IntoView {
    let (sheet, classes) = page_grid_styles();
    view! {
        <style>{sheet}</style>
        <Flex vertical=true gap=FlexGap::Large>
            <EntityTopBar schema_name=schema_name current=None />
            <Skeleton><SkeletonItem width="320px" height="28px" /></Skeleton>
            <Grid config=GridConfig::with_gaps(2, 24, 24) class=classes.page_grid>
                <GridItem class=classes.aside_column>
                    <Card>
                        <CardHeader><Subtitle2>"Owner"</Subtitle2></CardHeader>
                        <CardContent>
                            <Skeleton><SkeletonItem width="100%" height="48px" /></Skeleton>
                        </CardContent>
                    </Card>
                </GridItem>
                <GridItem class=classes.main_column>
                    <Flex vertical=true gap=FlexGap::Large>
                        <EntityFieldsCardSkeleton />
                        <Card>
                            <CardHeader><Subtitle2>"Connections"</Subtitle2></CardHeader>
                            <CardContent>
                                <Skeleton><SkeletonItem width="100%" height="64px" /></Skeleton>
                            </CardContent>
                        </Card>
                    </Flex>
                </GridItem>
            </Grid>
        </Flex>
    }
}

#[component]
fn EntityFoundView(view: EntityView) -> impl IntoView {
    let (sheet, classes) = page_grid_styles();
    let title = record_title(&view);
    let schema_name = view.schema.name.clone();
    let record_id = view.record.id.clone();
    let caption = format!("{schema_name} · {record_id}");

    let privacy_eval_res = Resource::new(
        {
            let (s, e) = (schema_name.clone(), record_id.clone());
            move || (s.clone(), e.clone())
        },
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

    let owner = view.owner.clone();
    let record = view.record.clone();
    let deletions = view.deletions.clone();
    let fields = view.schema.fields.clone();
    let values = view.record.values.clone();
    let hidden_fields = view.hidden_fields.clone();
    let hidden_policies = view.hidden_field_policies.clone();
    let connections = view.schema.connections.clone();
    let links = view.record.links.clone();
    let inverse = view.inverse_connections.clone();
    let (s1, s2, s3, s4, s5) = (
        schema_name.clone(),
        schema_name.clone(),
        schema_name.clone(),
        schema_name.clone(),
        schema_name.clone(),
    );

    view! {
        <style>{sheet}</style>
        <Flex vertical=true gap=FlexGap::Large>
            <EntityTopBar schema_name=s1 current=Some(title.clone()) />
            <div data-testid="valence-entity-header">
                <Flex vertical=true gap=FlexGap::Small>
                    <Title3>{title}</Title3>
                    <Caption1 color=ThemeColor::NeutralForeground3>{caption}</Caption1>
                </Flex>
            </div>
            <div data-testid="valence-entity-shown-under">
                <MessageBar intent=MessageBarIntent::Info>
                    <MessageBarBody>
                        "Shown under the console's declared use "
                        <strong>{SHOWN_UNDER_USE}</strong>
                        ". You see the fields this record's read policy lets you read."
                    </MessageBarBody>
                </MessageBar>
            </div>
            <Grid config=GridConfig::with_gaps(2, 24, 24) class=classes.page_grid>
                <GridItem class=classes.aside_column>
                    <Flex vertical=true gap=FlexGap::Large>
                        <EntityOwnerCard owner=owner />
                        <EntityQuickActionsCard schema_name=s2 record=record />
                        <EntityDeletionsCard deletions=deletions />
                    </Flex>
                </GridItem>
                <GridItem class=classes.main_column>
                    <Flex vertical=true gap=FlexGap::Large>
                        <EntityFieldsCard
                            schema_name=s3
                            schema_fields=fields
                            record_values=values
                            hidden_fields=hidden_fields
                            hidden_field_policies=hidden_policies.clone()
                        />
                        <EntityConnectionsCard
                            schema_name=s4
                            schema_connections=connections
                            links=links
                            hidden_field_policies=hidden_policies
                            inverse_connections=inverse
                        />
                        <Suspense fallback=|| view! {
                            <Card>
                                <CardHeader><Subtitle2>"Privacy"</Subtitle2></CardHeader>
                                <CardContent>
                                    <Skeleton><SkeletonItem width="100%" height="64px" /></Skeleton>
                                </CardContent>
                            </Card>
                        }>
                            {move || privacy_eval_res.get().map(|r| match r {
                                Ok(data) => view! { <EntityPrivacyEvalCard data=data /> }.into_any(),
                                Err(err) => view! {
                                    <MessageBar intent=MessageBarIntent::Error>
                                        {format!("Failed to load privacy evaluation: {err}")}
                                    </MessageBar>
                                }
                                .into_any(),
                            })}
                        </Suspense>
                        <EntityItersCard schema_name=s5 entity_id=record_id.clone() />
                    </Flex>
                </GridItem>
            </Grid>
        </Flex>
    }
}

#[component]
fn Fact(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <Flex vertical=true gap=FlexGap::Small>
            <Caption1 color=ThemeColor::NeutralForeground3>{label}</Caption1>
            <div>{children()}</div>
        </Flex>
    }
}

/// A record the viewer may not read: says it exists, names the policy, and shows only what
/// the viewer could read anyway.
#[component]
fn EntityHiddenView(hidden: HiddenRecord) -> impl IntoView {
    let schema_name = hidden.schema_name.clone();
    let back_href = valence_backend::valence_schema_path(&schema_name);
    let sentence = hidden_record_sentence(&schema_name, &hidden.policy);
    let empty_record = EntityRecord {
        id: hidden.entity_id.clone(),
        values: Default::default(),
        links: Default::default(),
    };
    let deletions_text = match hidden.deletions.len() {
        0 => "None".to_string(),
        1 => "1 deletion run".to_string(),
        n => format!("{n} deletion runs"),
    };
    let schema_link = valence_backend::valence_schema_path(&schema_name);
    let back_label = format!("Back to {schema_name}");
    let (crumb_schema, actions_schema, fact_schema) = (
        schema_name.clone(),
        schema_name.clone(),
        schema_name.clone(),
    );
    let crumb_id = hidden.entity_id.clone();
    let owner = hidden.owner.clone();
    let created_at = hidden.created_at.clone();
    let deletions = hidden.deletions.clone();
    view! {
        <Flex vertical=true gap=FlexGap::Large>
            <EntityTopBar schema_name=crumb_schema current=Some(crumb_id) />
            <div data-testid="valence-entity-hidden">
                <EmptyState
                    message="You can't read this record"
                    description=sentence
                    icon=icondata::AiLockOutlined
                />
            </div>
            <div data-testid="valence-entity-hidden-back">
                <A href=back_href>
                    <Button appearance=ButtonAppearance::Secondary>{back_label}</Button>
                </A>
            </div>
            <EntityQuickActionsCard schema_name=actions_schema record=empty_record />
            <div data-testid="valence-entity-hidden-facts">
                <Card>
                    <CardHeader><Subtitle2>"What you can see"</Subtitle2></CardHeader>
                    <CardContent>
                        <AutoGrid min="180px">
                            <Fact label="Schema">
                                <A href=schema_link>{fact_schema}</A>
                            </Fact>
                            <Fact label="Owner">
                                {match owner {
                                    Some(owner) => view! {
                                        <Persona config=PersonaConfig::named(owner.name.clone())>
                                            <PersonaSecondaryText slot>
                                                {if owner.handle.is_empty() { String::new() } else { format!("@{}", owner.handle) }}
                                            </PersonaSecondaryText>
                                        </Persona>
                                    }
                                    .into_any(),
                                    None => view! { <Body1>"No owner recorded"</Body1> }.into_any(),
                                }}
                            </Fact>
                            <Fact label="Created">
                                {match created_at {
                                    Some(at) => view! { <Timestamp value=at /> }.into_any(),
                                    None => view! { <Body1>"Not recorded"</Body1> }.into_any(),
                                }}
                            </Fact>
                            <Fact label="Deletions">
                                <Body1>{deletions_text}</Body1>
                            </Fact>
                        </AutoGrid>
                    </CardContent>
                </Card>
            </div>
            {(!deletions.is_empty()).then(|| view! {
                <EntityDeletionsCard deletions=deletions />
            })}
        </Flex>
    }
}

/// No record in the schema has this id.
#[component]
fn EntityMissingView(schema_name: String, entity_id: String) -> impl IntoView {
    let back_href = valence_backend::valence_schema_path(&schema_name);
    let back_label = format!("Back to {schema_name}");
    let message = format!("No {schema_name} with this id");
    let description = format!(
        "Nothing in {schema_name} has the id {entity_id}. It may have been deleted, or the id \
         may be mistyped. Deleted records show in Deletions."
    );
    view! {
        <Flex vertical=true gap=FlexGap::Large>
            <EntityTopBar schema_name=schema_name current=Some(entity_id) />
            <div data-testid="valence-entity-missing">
                <EmptyState
                    message=message
                    description=description
                    icon=icondata::AiSearchOutlined
                />
            </div>
            <Flex gap=FlexGap::Medium wrap=FlexWrap::Wrap>
                <A href=back_href>
                    <Button appearance=ButtonAppearance::Secondary>{back_label}</Button>
                </A>
                <A href="/valence/deletions">
                    <Button appearance=ButtonAppearance::Secondary>"Search Deletions"</Button>
                </A>
            </Flex>
        </Flex>
    }
}
