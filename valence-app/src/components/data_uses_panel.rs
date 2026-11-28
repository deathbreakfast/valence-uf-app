//! Shared Data uses panel: op tabs + purpose markdown + View source.

use leptos::prelude::*;
use orbital::components::{
    Caption1, Card, CardContent, EmptyState, Link, MarkdownView, MessageBar, MessageBarIntent,
    ScrollArea, Stack, StackConfig, Tag, ThemeColor,
};
use orbital::primitives::{Badge, BadgeColor, Flex, FlexAlign, FlexGap, FlexWrap, Tab, TabList};
use orbital_markdown::OrbitalMarkdownOptions;
use turf::inline_style_sheet_values;

use crate::components::ValenceHelpCardHeader;
use crate::server::{DataUseReach, DataUseRow, DATA_USE_CATALOG_NOT_INSTALLED};

const BODY_STACK: StackConfig = StackConfig {
    gap: FlexGap::Size(16),
    horizontal: false,
    align: None,
    justify: None,
};

const META_GAP: FlexGap = FlexGap::Size(8);
const SOURCE_GAP: FlexGap = FlexGap::Size(4);

/// Failure loading a Data uses surface.
///
/// A host that never installed its catalog gets its own state, so a wiring defect
/// never reads as "this deployment declares no uses".
#[component]
pub fn DataUsesLoadError(
    /// Error from the data-use server fn.
    error: ServerFnError,
    /// What failed to load, for the generic error line (e.g. `data uses`).
    what: &'static str,
) -> impl IntoView {
    let message = error.to_string();
    if message.contains(DATA_USE_CATALOG_NOT_INSTALLED) {
        view! {
            <div data-testid="valence-data-uses-catalog-missing">
                <EmptyState
                    message="Data-use catalog not installed"
                    description="This host never installed its data-use catalog at startup, so declared uses can't be listed. The operator needs to install it when the server boots."
                />
            </div>
        }
        .into_any()
    } else {
        view! {
            <MessageBar intent=MessageBarIntent::Error>
                {format!("Failed to load {what}: {message}")}
            </MessageBar>
        }
        .into_any()
    }
}

#[cfg(all(test, feature = "ssr"))]
mod load_error_tests {
    use super::*;

    fn render(error: ServerFnError) -> String {
        Owner::new().with(|| view! { <DataUsesLoadError error=error what="data uses" /> }.to_html())
    }

    #[test]
    fn not_installed_renders_catalog_missing_state() {
        let html = render(ServerFnError::new(format!(
            "{DATA_USE_CATALOG_NOT_INSTALLED}: host never installed it"
        )));
        assert!(html.contains("valence-data-uses-catalog-missing"), "{html}");
        assert!(html.contains("Data-use catalog not installed"), "{html}");
        assert!(!html.contains("No declared uses"), "{html}");
    }

    #[test]
    fn other_errors_render_message_bar() {
        let html = render(ServerFnError::new("auth: Authentication required"));
        assert!(html.contains("Failed to load data uses"), "{html}");
        assert!(
            !html.contains("valence-data-uses-catalog-missing"),
            "{html}"
        );
    }
}

/// "Can reach" text for a cross-schema use.
pub fn reach_text(reach: &DataUseReach) -> String {
    match reach {
        DataUseReach::Every => {
            "Every schema; a record shows only if its read policy allows".to_string()
        }
        DataUseReach::Inbound => "Schemas with a connection to the open record".to_string(),
        DataUseReach::Schemas(names) => names.join(", "),
        DataUseReach::Undeclared => "Not declared in the catalog".to_string(),
    }
}

#[cfg(test)]
mod reach_tests {
    use super::reach_text;
    use crate::server::DataUseReach;

    #[test]
    fn reach_text_reads_plainly() {
        assert_eq!(
            reach_text(&DataUseReach::Every),
            "Every schema; a record shows only if its read policy allows"
        );
        assert_eq!(
            reach_text(&DataUseReach::Schemas(vec!["todo".into(), "tag".into()])),
            "todo, tag"
        );
        assert_eq!(
            reach_text(&DataUseReach::Undeclared),
            "Not declared in the catalog"
        );
    }
}

/// Orbital card listing declared data uses, filtered by operation tabs.
#[component]
pub fn DataUsesPanel(
    /// Spotlight / test id root (e.g. `valence-schema-data-uses`).
    panel_id: &'static str,
    /// Card title.
    title: &'static str,
    /// Card description under the title.
    description: &'static str,
    /// Rows from the matching server fn.
    rows: Vec<DataUseRow>,
    /// When true, show Referenced Reads / Referenced Updates tabs (schema pages only).
    #[prop(default = false)]
    show_referenced: bool,
    /// When true, show which schemas each use can reach (Unscoped uses).
    #[prop(default = false)]
    show_reach: bool,
) -> impl IntoView {
    let tab = RwSignal::new("read".to_string());
    let rows = StoredValue::new(rows);
    let show_referenced = StoredValue::new(show_referenced);

    let (style_sheet, class_names) = inline_style_sheet_values! {
        .Card {
            width: 100%;
            margin: 0;
        }

        .ListPane {
            max-height: 28rem;
            overflow-y: auto;
            display: flex;
            flex-direction: column;
            gap: var(--spacingVerticalXL);
        }

        .Row {
            display: flex;
            flex-direction: column;
            gap: var(--spacingVerticalS);
            padding-bottom: var(--spacingVerticalL);
            border-bottom: 1px solid var(--colorNeutralStroke2);
        }

        .Row:last-child {
            padding-bottom: 0;
            border-bottom: none;
        }

        .PurposeHtml {
            font-size: var(--fontSizeBase300);
            line-height: var(--lineHeightBase300);
            color: var(--colorNeutralForeground1);
        }

        .PurposeHtml p {
            margin: 0 0 var(--spacingVerticalXS) 0;
        }

        .PurposeHtml p:last-child {
            margin-bottom: 0;
        }

        .TabsScroll {
            width: 100%;
            max-width: 100%;
        }
    };

    let count_for =
        move |op: &'static str| rows.get_value().into_iter().filter(|r| r.op == op).count();

    view! {
        <style>{style_sheet}</style>
        <div id=panel_id data-testid=panel_id style="width: 100%;">
            <Card class=class_names.card>
                <ValenceHelpCardHeader title=title description=description />
                <CardContent>
                    <Stack config=BODY_STACK>
                        <ScrollArea
                            horizontal=true
                            class=class_names.tabs_scroll
                            style="width: 100%; max-width: 100%;"
                        >
                            <TabList selected_value=tab>
                                <Tab value="read".to_string()>
                                    {move || format!("Reads ({})", count_for("read"))}
                                </Tab>
                                <Tab value="create".to_string()>
                                    {move || format!("Creates ({})", count_for("create"))}
                                </Tab>
                                <Tab value="update".to_string()>
                                    {move || format!("Updates ({})", count_for("update"))}
                                </Tab>
                                <Tab value="delete".to_string()>
                                    {move || format!("Deletes ({})", count_for("delete"))}
                                </Tab>
                                {show_referenced.get_value().then(|| view! {
                                    <Tab value="referenced_read".to_string()>
                                        {move || format!("Referenced Reads ({})", count_for("referenced_read"))}
                                    </Tab>
                                    <Tab value="referenced_update".to_string()>
                                        {move || format!("Referenced Updates ({})", count_for("referenced_update"))}
                                    </Tab>
                                })}
                            </TabList>
                        </ScrollArea>

                        <div class=class_names.list_pane>
                            {move || {
                                let op = tab.get();
                                let filtered: Vec<DataUseRow> = rows
                                    .get_value()
                                    .into_iter()
                                    .filter(|r| r.op == op)
                                    .collect();
                                if filtered.is_empty() {
                                    view! {
                                        <EmptyState
                                            message="No declared uses"
                                            description="Nothing in this tab for the current catalog snapshot."
                                        />
                                    }
                                    .into_any()
                                } else {
                                    let row_class = class_names.row;
                                    let purpose_class = class_names.purpose_html;
                                    filtered
                                        .into_iter()
                                        .map(move |row| {
                                            let purpose = row.purpose.clone();
                                            let via = row.via_trait.clone();
                                            let source_schema = row.source_schema.clone();
                                            let source_url = row.source_url.clone();
                                            let method = row.method.clone();
                                            let file = row.file.clone();
                                            let line = row.line;
                                            let crate_name = row.crate_name.clone();
                                            let console = row.console;
                                            let reach = show_reach.then(|| reach_text(&row.can_reach));
                                            let user_data = show_reach && row.reaches_user_data;
                                            view! {
                                                <div class=row_class data-testid="valence-data-use-row">
                                                    <MarkdownView
                                                        markdown=purpose
                                                        render_options=OrbitalMarkdownOptions::default()
                                                        class=purpose_class
                                                    />
                                                    <Flex
                                                        gap=META_GAP
                                                        align=FlexAlign::Center
                                                        wrap=FlexWrap::Wrap
                                                    >
                                                        {console.then(|| view! {
                                                            <span data-testid="valence-data-use-console">
                                                                <Tag>"Valence console"</Tag>
                                                            </span>
                                                        })}
                                                        {via.map(|t| view! {
                                                            <Tag>{format!("via {t}")}</Tag>
                                                        })}
                                                        {source_schema.map(|src| {
                                                            let href = valence_backend::valence_schema_path(&src);
                                                            let label = src.clone();
                                                            view! {
                                                                <Flex
                                                                    gap=SOURCE_GAP
                                                                    align=FlexAlign::Center
                                                                    wrap=FlexWrap::NoWrap
                                                                >
                                                                    <Caption1 color=ThemeColor::NeutralForeground3>
                                                                        "Source"
                                                                    </Caption1>
                                                                    <Link href=href inline=true>
                                                                        {label}
                                                                    </Link>
                                                                </Flex>
                                                            }
                                                        })}
                                                        <Caption1 color=ThemeColor::NeutralForeground3>
                                                            {format!("{crate_name} · {method}")}
                                                        </Caption1>
                                                        <Caption1 color=ThemeColor::NeutralForeground3>
                                                            {format!("{file}:{line}")}
                                                        </Caption1>
                                                        {(!source_url.is_empty()).then(|| {
                                                            let href = source_url.clone();
                                                            view! {
                                                                <Link href=href inline=true>
                                                                    "View source"
                                                                </Link>
                                                            }
                                                        })}
                                                    </Flex>
                                                    {reach.map(|reach| view! {
                                                        <Flex
                                                            gap=META_GAP
                                                            align=FlexAlign::Center
                                                            wrap=FlexWrap::Wrap
                                                            attr:data-testid="valence-data-use-reach"
                                                        >
                                                            <Caption1 color=ThemeColor::NeutralForeground3>
                                                                "Can reach"
                                                            </Caption1>
                                                            <Caption1>{reach}</Caption1>
                                                            {user_data.then(|| view! {
                                                                <span data-testid="valence-data-use-user-data">
                                                                    <Badge color=BadgeColor::Warning>"Reaches user data"</Badge>
                                                                </span>
                                                            })}
                                                        </Flex>
                                                    })}
                                                </div>
                                            }
                                        })
                                        .collect_view()
                                        .into_any()
                                }
                            }}
                        </div>
                    </Stack>
                </CardContent>
            </Card>
        </div>
    }
}
