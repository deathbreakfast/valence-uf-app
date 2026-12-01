use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::NavigateOptions;
use orbital::components::{
    Caption1, ContentContainer, EmptyState, Persona, PersonaConfig, ThemeColor, Title3,
};
use orbital::primitives::*;
use orbital_data::{DataRecord, DataValue};
use orbital_paging::{Page, PageRequest};
use uf_product::primitives::Timestamp;

use crate::pages::schema::components::deletion_run_row::deletion_steps_progress;
use crate::pages::schema::components::deletion_run_status_badge::DeletionRunStatusBadge;
use crate::server::{list_deletion_runs_page, DeletionRunDetail};

const PAGE_SIZE: u32 = 25;

/// List tabs and their `?tab=` values.
const TABS: [(&str, &str); 4] = [
    ("all", "All"),
    ("in_progress", "In progress"),
    ("failed", "Failed"),
    ("done", "Done"),
];

fn tab_from_query(raw: Option<String>) -> String {
    let raw = raw.unwrap_or_default();
    if TABS.iter().any(|(value, _)| *value == raw) {
        raw
    } else {
        "all".to_string()
    }
}

fn text(record: &DataRecord, key: &str) -> String {
    match record.get(key) {
        Some(DataValue::Text(s)) | Some(DataValue::Category(s)) => s.clone(),
        _ => String::new(),
    }
}

fn detail_to_record(d: DeletionRunDetail) -> DataRecord {
    let progress = deletion_steps_progress(
        d.run.completed_steps + d.run.failed_steps,
        d.run.total_steps,
    );
    let href = valence_backend::valence_deletion_run_path(&d.run.root_table, &d.run.run_id);
    DataRecord::new(
        d.run.run_id.clone(),
        HashMap::from([
            ("what".into(), DataValue::Text(d.what)),
            ("href".into(), DataValue::Text(href)),
            ("requested_by".into(), DataValue::Text(d.requested_by)),
            (
                "reason".into(),
                DataValue::Text(d.reason.unwrap_or_else(|| "—".to_string())),
            ),
            ("status".into(), DataValue::Category(d.run.status)),
            ("progress".into(), DataValue::Text(progress)),
            ("requested".into(), DataValue::Text(d.run.requested_at)),
            ("due".into(), DataValue::Text(d.due_at.unwrap_or_default())),
        ]),
    )
}

fn deletion_columns() -> Vec<DataTableColumnDef> {
    let what_view = Arc::new(|record: DataRecord| {
        let href = text(&record, "href");
        view! { <A href=href>{text(&record, "what")}</A> }.into_any()
    });
    let person_view = Arc::new(|record: DataRecord| {
        view! { <Persona config=PersonaConfig::named(text(&record, "requested_by")) /> }.into_any()
    });
    let status_view = Arc::new(|record: DataRecord| {
        view! { <DeletionRunStatusBadge status=text(&record, "status") /> }.into_any()
    });
    let requested_view = Arc::new(|record: DataRecord| {
        view! { <Timestamp value=text(&record, "requested") /> }.into_any()
    });
    let due_view = Arc::new(|record: DataRecord| {
        let due = text(&record, "due");
        if due.is_empty() {
            view! { <span>"—"</span> }.into_any()
        } else {
            view! { <Timestamp value=due style=TimestampStyle::Date /> }.into_any()
        }
    });
    vec![
        DataTableColumnDef::new("what", "What")
            .with_sortable(false)
            .with_cell_view(what_view),
        DataTableColumnDef::new("requested_by", "Requested by")
            .with_sortable(false)
            .with_cell_view(person_view),
        DataTableColumnDef::new("reason", "Reason").with_sortable(false),
        DataTableColumnDef::new("status", "Status")
            .with_sortable(false)
            .with_cell_view(status_view),
        DataTableColumnDef::new("progress", "Progress").with_sortable(false),
        DataTableColumnDef::new("requested", "Requested")
            .with_sortable(false)
            .with_cell_view(requested_view),
        DataTableColumnDef::new("due", "Due by")
            .with_sortable(false)
            .with_cell_view(due_view),
    ]
}

#[component]
pub fn ValenceDeletionIndexPage() -> impl IntoView {
    let query = use_query_map();
    let navigate = use_navigate();
    // The tab only sets the table's initial state and drives refetches; it never keys a
    // boundary, so switching tabs keeps the page mounted.
    let tab = RwSignal::new(tab_from_query(query.get_untracked().get("tab")));
    let refresh = RwSignal::new(0u32);
    let load_error = RwSignal::new(None::<String>);

    Effect::new(move |prev: Option<String>| {
        let current = tab.get();
        if prev.as_ref().is_some_and(|p| *p != current) {
            let href = if current == "all" {
                "/valence/deletions".to_string()
            } else {
                format!("/valence/deletions?tab={current}")
            };
            navigate(
                &href,
                NavigateOptions {
                    replace: true,
                    scroll: false,
                    ..Default::default()
                },
            );
            refresh.update(|n| *n += 1);
        }
        current
    });

    let fetcher: PageFetcher = Arc::new(move |request: PageRequest| {
        let tab_value = tab.get_untracked();
        Box::pin(async move {
            match list_deletion_runs_page(request, tab_value).await {
                Ok(page) => {
                    load_error.set(None);
                    Ok(Page {
                        items: page.items.into_iter().map(detail_to_record).collect(),
                        has_more: page.has_more,
                        total_count: page.total_count,
                        next_request_offset: page.next_request_offset,
                        next_cursor: page.next_cursor,
                    })
                }
                Err(e) => {
                    load_error.set(Some(e.to_string()));
                    Ok(Page {
                        items: Vec::new(),
                        has_more: false,
                        total_count: Some(0),
                        next_request_offset: None,
                        next_cursor: None,
                    })
                }
            }
        }) as Pin<Box<dyn Future<Output = Result<Page<DataRecord>, ServerFnError>> + Send>>
    });

    view! {
        <div id="valence-deletions-page">
            <ContentContainer data_testid="valence-deletion-index-page">
                <Flex vertical=true gap=FlexGap::Large>
                    <Flex vertical=true gap=FlexGap::Small>
                        <Title3>"Deletions"</Title3>
                        <Caption1 color=ThemeColor::NeutralForeground3>
                            "Every request to remove records, who asked, and the date it must finish by."
                        </Caption1>
                    </Flex>
                    <div data-testid="valence-deletions-info">
                        <MessageBar intent=MessageBarIntent::Info>
                            <MessageBarBody>
                                "Everyone signed in can see this list. It names the person a deletion is for; record ids and values stay on the run page."
                            </MessageBarBody>
                        </MessageBar>
                    </div>
                    <div data-testid="valence-deletions-tabs">
                        <TabList selected_value=tab>
                            {TABS
                                .iter()
                                .map(|(value, label)| view! { <Tab value=value.to_string()>{*label}</Tab> })
                                .collect_view()}
                        </TabList>
                    </div>
                    {move || load_error.get().map(|_| view! {
                        <div data-testid="valence-deletions-error">
                            <MessageBar intent=MessageBarIntent::Error>
                                <MessageBarBody>
                                    <MessageBarTitle>"Couldn't load deletions"</MessageBarTitle>
                                    "Valence didn't answer. Nothing changed in your data; this page just can't read it right now."
                                </MessageBarBody>
                                <MessageBarActions>
                                    <Button
                                        appearance=ButtonAppearance::Secondary
                                        on_click=Callback::new(move |_| refresh.update(|n| *n += 1))
                                    >
                                        "Try again"
                                    </Button>
                                </MessageBarActions>
                            </MessageBar>
                        </div>
                    })}
                    <div id="valence-deletions-list">
                        <DataTable
                            data_source=DataTableSource::Server {
                                fetcher,
                                page_size: PAGE_SIZE,
                            }
                            paging=PagingMode::Paged
                            features=DataTableFeatures::LIST_VIEW
                            list_view=ListViewConfig::new("what")
                                .with_secondary_fields(vec![
                                    "status".into(),
                                    "requested_by".into(),
                                    "reason".into(),
                                    "progress".into(),
                                ])
                                .with_breakpoint_px(768)
                            columns=deletion_columns()
                            sortable=false
                            loading_style=DataTableLoadingStyle::SkeletonRows(5)
                            refresh_signal=Signal::derive(move || refresh.get())
                            toolbar_config=DataTableToolbarConfig {
                                quick_search: true,
                                filter_panel: false,
                                column_picker: false,
                                pivot: false,
                                export_menu: false,
                            }
                            header_chrome=DataTableHeaderChromeConfig {
                                column_menu: false,
                                column_filter_button: false,
                                column_hide: false,
                                show_table_grid: true,
                            }
                        >
                            <DataTableEmptyView slot>
                                {move || load_error.get().is_none().then(|| view! {
                                    <div data-testid="valence-deletions-empty">
                                        <EmptyState
                                            message="No deletions yet"
                                            description="When a member closes their account, or an admin uses Delete this record, the request shows here with its progress."
                                        />
                                    </div>
                                })}
                            </DataTableEmptyView>
                        </DataTable>
                    </div>
                </Flex>
            </ContentContainer>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::tab_from_query;

    #[test]
    fn unknown_tabs_fall_back_to_all() {
        assert_eq!(tab_from_query(Some("failed".into())), "failed");
        assert_eq!(tab_from_query(Some("bogus".into())), "all");
        assert_eq!(tab_from_query(None), "all");
    }
}
