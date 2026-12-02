//! `/valence/storage`: how much space each schema takes in the database, and roughly what it
//! costs. For site owners (`ValenceAdmin`) only.
//!
//! The page reads [`get_site_storage`], which answers from the newest daily run in the Spectra
//! storage tables. Until the host's `valence.storage-daily` Chronon job has run, every size is
//! blank and the page shows its "Not measured yet" state, never an error. The banners for the
//! other fallbacks (stale, estimated, failed schemas, copies assumed, no price) live in
//! [`banners`]; the cost settings dialog lives in [`settings`].
//!
//! A host that runs Chronon installs a [`StorageRunHook`] so the Daily storage run card
//! can offer Run now and Open in Chronon. Without one the card says the run
//! isn't scheduled on this host.

mod banners;
mod settings;

use ::orbital::components::*;
use ::orbital::primitives::*;
use leptos::prelude::*;
use leptos_router::{lazy_route, LazyRoute};
use serde::{Deserialize, Serialize};
use valence_backend::storage::{
    CopiesSource, HistoryState, MeasureHow, OwnerTotal, PriceState, SchemaRow, SiteStorage,
    SizeState, BYTES_PER_GB,
};

use crate::server::get_site_storage;

use banners::StorageBanners;
use settings::StorageSettingsDialog;

/// Chronon job that measures storage once a day.
pub const STORAGE_DAILY_JOB: &str = "valence.storage-daily";

// ---------------------------------------------------------------------------------------------
// Server functions
// ---------------------------------------------------------------------------------------------

/// Future returned by a [`StorageRunHook`]: the started run's id, or why it couldn't start.
#[cfg(feature = "ssr")]
pub type StorageRunFuture =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, String>> + Send>>;

/// Lets a host that runs Chronon start `valence.storage-daily` from the Storage page.
///
/// Install it once at startup with [`set_storage_run_hook`]. A hook in the request's Leptos
/// context wins over the installed one. `chronon_url` is where Open in Chronon goes, usually
/// the job's page.
///
/// ```rust,ignore
/// valence_app::set_storage_run_hook(Some(valence_app::StorageRunHook::new(
///     "/chronon/jobs/42",
///     || async { chronon.run_now("valence.storage-daily").await.map_err(|e| e.to_string()) },
/// )));
/// ```
#[cfg(feature = "ssr")]
#[derive(Clone)]
pub struct StorageRunHook {
    chronon_url: String,
    run: std::sync::Arc<dyn Fn() -> StorageRunFuture + Send + Sync>,
}

#[cfg(feature = "ssr")]
impl StorageRunHook {
    /// A hook that opens `chronon_url` and starts a run with `run`.
    pub fn new<F, Fut>(chronon_url: impl Into<String>, run: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<String, String>> + Send + 'static,
    {
        Self {
            chronon_url: chronon_url.into(),
            run: std::sync::Arc::new(move || Box::pin(run())),
        }
    }

    /// Where Open in Chronon goes.
    pub fn chronon_url(&self) -> &str {
        &self.chronon_url
    }

    /// Starts a run and returns its id.
    pub async fn run(&self) -> Result<String, String> {
        (self.run)().await
    }
}

#[cfg(feature = "ssr")]
impl std::fmt::Debug for StorageRunHook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StorageRunHook")
            .field("chronon_url", &self.chronon_url)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "ssr")]
static STORAGE_RUN_HOOK: std::sync::RwLock<Option<StorageRunHook>> = std::sync::RwLock::new(None);

/// Installs (or, with `None`, removes) the process-wide [`StorageRunHook`].
#[cfg(feature = "ssr")]
pub fn set_storage_run_hook(hook: Option<StorageRunHook>) {
    *STORAGE_RUN_HOOK
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = hook;
}

/// The request's hook, else the installed one.
#[cfg(feature = "ssr")]
fn storage_run_hook() -> Option<StorageRunHook> {
    use_context::<StorageRunHook>().or_else(|| {
        STORAGE_RUN_HOOK
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    })
}

/// What the Storage page knows about the host's Chronon, when it runs one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageRunHost {
    /// Where Open in Chronon goes.
    pub chronon_url: String,
}

/// The host's Chronon link, or `None` when the host provides no [`StorageRunHook`].
#[uf_product_macros::server(permission = "ValenceAdmin")]
pub async fn get_storage_run_host() -> Result<Option<StorageRunHost>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        Ok(storage_run_hook().map(|hook| StorageRunHost {
            chronon_url: hook.chronon_url().to_string(),
        }))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!("SSR only")
    }
}

/// Starts `valence.storage-daily` now through the host's [`StorageRunHook`] and returns the
/// run id. Errors when the host runs no Chronon.
#[uf_product_macros::server(permission = "ValenceAdmin")]
pub async fn run_storage_now() -> Result<String, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let hook = storage_run_hook()
            .ok_or_else(|| ServerFnError::new("unavailable: Chronon isn't running on this host"))?;
        hook.run().await.map_err(|e| {
            tracing::warn!(target: "valence_app::storage", error = %e, "storage run now failed");
            ServerFnError::new(format!("io: couldn't start {STORAGE_DAILY_JOB}: {e}"))
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!("SSR only")
    }
}

/// Whether a server fn error is the `ValenceAdmin` gate saying no.
pub(crate) fn is_permission_denied(e: &ServerFnError) -> bool {
    let text = e.to_string();
    text.contains("permission_denied::") || text.contains("Permission denied")
}

// ---------------------------------------------------------------------------------------------
// Route
// ---------------------------------------------------------------------------------------------

/// Lazy `/valence/storage`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ValenceStorageRoute;

#[lazy_route]
impl LazyRoute for ValenceStorageRoute {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <ValenceStoragePage /> }.into_any()
    }
}

// ---------------------------------------------------------------------------------------------
// Page
// ---------------------------------------------------------------------------------------------

/// The Storage page.
#[component]
pub fn ValenceStoragePage() -> impl IntoView {
    // Keyed only on this counter: opening the dialog or a banner action never refetches.
    let refresh = RwSignal::new(0u32);
    let storage = Resource::new(move || refresh.get(), |_| get_site_storage());
    let run_host = Resource::new(|| (), |_| get_storage_run_host());
    let settings_open = RwSignal::new(false);
    let reload = Callback::new(move |()| refresh.update(|n| *n += 1));

    view! {
        <ContentContainer max_width="1200px" data_testid="valence-storage-page">
            <Flex vertical=true gap=FlexGap::Large>
                <Flex vertical=true gap=FlexGap::Small>
                    <Title3>"Storage"</Title3>
                    <Body1>"How much space each schema takes in the database, and roughly what it costs."</Body1>
                </Flex>
                <Transition fallback=|| view! { <StorageSkeleton /> }>
                    {move || Suspend::new(async move {
                        let host = run_host.await.ok().flatten();
                        match storage.await {
                            Ok(site) => view! {
                                <StorageBody site=site host=host settings_open=settings_open reload=reload />
                            }.into_any(),
                            Err(e) if is_permission_denied(&e) => view! { <StorageDenied /> }.into_any(),
                            Err(e) => view! {
                                <div data-testid="storage-error">
                                    <MessageBar intent=MessageBarIntent::Error>
                                        <MessageBarBody>
                                            <MessageBarTitle>"Storage didn't load"</MessageBarTitle>
                                            {e.to_string()}
                                        </MessageBarBody>
                                        <MessageBarActions>
                                            <Button on_click=Callback::new(move |_| reload.run(()))>"Try again"</Button>
                                        </MessageBarActions>
                                    </MessageBar>
                                </div>
                            }.into_any(),
                        }
                    })}
                </Transition>
            </Flex>
        </ContentContainer>
    }
}

/// Placeholder while the first read is in flight: the card chrome with skeleton values.
#[component]
fn StorageSkeleton() -> impl IntoView {
    let stat = || {
        view! {
            <Card>
                <CardContent>
                    <Skeleton><SkeletonItem /><SkeletonItem /></Skeleton>
                </CardContent>
            </Card>
        }
    };
    view! {
        <div data-testid="storage-loading">
            <Flex vertical=true gap=FlexGap::Large>
                <AutoGrid min="200px" gap=SpacingSize::Size160>
                    {stat()}{stat()}{stat()}{stat()}
                </AutoGrid>
                <Card>
                    <CardHeader><Subtitle1>"By schema"</Subtitle1></CardHeader>
                    <CardContent>
                        <Skeleton><SkeletonItem /><SkeletonItem /><SkeletonItem /></Skeleton>
                    </CardContent>
                </Card>
            </Flex>
        </div>
    }
}

/// A member without `ValenceAdmin` who followed a pasted link.
#[component]
fn StorageDenied() -> impl IntoView {
    let navigate = leptos_router::hooks::use_navigate();
    let open_your_data = Callback::new(move |_| navigate(crate::paths::ME, Default::default()));
    view! {
        <div data-testid="storage-denied">
            <Flex vertical=true gap=FlexGap::Medium>
                <EmptyState
                    message="Storage is for site owners"
                    description="It shows how much space the whole database takes and what it costs. Your data shows what your own records take up."
                    icon=icondata::AiLockOutlined
                />
                <div data-testid="storage-denied-open-your-data">
                    <Button appearance=ButtonAppearance::Primary on_click=open_your_data>"Open Your data"</Button>
                </div>
            </Flex>
        </div>
    }
}

#[component]
fn StorageBody(
    site: SiteStorage,
    host: Option<StorageRunHost>,
    settings_open: RwSignal<bool>,
    reload: Callback<()>,
) -> impl IntoView {
    let open_settings = Callback::new(move |()| settings_open.set(true));
    let view_state = StoredValue::new(site);
    let total_bytes =
        view_state.with_value(|s| s.view.totals.bytes.filter(|_| has_sizes(&s.view.size)));
    let copies = view_state.with_value(|s| s.view.copies);
    let chronon_url = host.as_ref().map(|h| h.chronon_url.clone());

    view! {
        <Flex vertical=true gap=FlexGap::Large>
            <StorageBanners site=view_state.get_value() chronon_url=chronon_url.clone() open_settings=open_settings />
            <StorageStats site=view_state.get_value() />
            <SchemaTableCard
                schemas=view_state.with_value(|s| s.view.schemas.clone())
                currency=view_state.with_value(|s| price_currency(&s.view.price))
            />
            <AutoGrid min="360px" gap=SpacingSize::Size160>
                <HistoryCard history=view_state.with_value(|s| s.view.history.clone()) reload=reload />
                <OwnersCard owners=view_state.with_value(|s| s.top_owners.clone()) price=view_state.with_value(|s| s.view.price.clone()) />
                <RunCard site=view_state.get_value() host=host reload=reload />
                <HowCard site=view_state.get_value() open_settings=open_settings />
            </AutoGrid>
            <StorageSettingsDialog open=settings_open total_bytes=total_bytes copies=copies on_saved=reload />
        </Flex>
    }
}

/// True when any schema's size is a sampled estimate.
pub(crate) fn any_estimated(schemas: &[SchemaRow]) -> bool {
    schemas.iter().any(|s| s.how == MeasureHow::Estimated)
}

/// True when the newest run's sizes are on the page.
pub(crate) fn has_sizes(size: &SizeState) -> bool {
    matches!(size, SizeState::Measured { .. } | SizeState::Stale { .. })
}

#[component]
fn StorageStats(site: SiteStorage) -> impl IntoView {
    let v = &site.view;
    let bytes = v.totals.bytes.filter(|_| has_sizes(&v.size));
    let n = v.copies.count();
    let size_value = match bytes {
        Some(b) if any_estimated(&v.schemas) => format!("About {}", format_bytes(b)),
        Some(b) => format_bytes(b),
        None => "Not measured".to_string(),
    };
    let copies_label = format!("Stored with {n} {}", plural(n, "copy", "copies"));
    let copies_value = bytes.map_or_else(|| "—".to_string(), |b| format_bytes(b.saturating_mul(n)));
    let cost_value = match (bytes, v.totals.cost, &v.price) {
        (None, _, _) => "Needs a size".to_string(),
        (Some(_), _, PriceState::Unset) => "Set a price".to_string(),
        (Some(_), Some(cost), PriceState::Set { currency, .. }) => format_cost(cost, currency),
        (Some(_), None, PriceState::Set { .. }) => "Needs a size".to_string(),
    };
    let rows_value = v.totals.rows.map_or_else(|| "—".to_string(), format_count);

    view! {
        <div data-testid="storage-stats">
            <AutoGrid min="200px" gap=SpacingSize::Size160>
                <div data-testid="storage-stat-size">
                    <StatCard label="Database size" value=size_value />
                </div>
                <div data-testid="storage-stat-copies">
                    <StatCard label=copies_label value=copies_value />
                </div>
                <div data-testid="storage-stat-cost">
                    <StatCard label="Estimated cost a month" value=cost_value />
                </div>
                <div data-testid="storage-stat-rows">
                    <StatCard label="Rows" value=rows_value />
                </div>
            </AutoGrid>
        </div>
    }
}

// ---------------------------------------------------------------------------------------------
// By schema
// ---------------------------------------------------------------------------------------------

fn how_label(how: MeasureHow) -> &'static str {
    match how {
        MeasureHow::Measured => "Measured",
        MeasureHow::Estimated => "Estimated",
        MeasureHow::NotMeasured => "Not measured",
        MeasureHow::Failed => "Couldn't measure",
    }
}

fn how_color(how: MeasureHow) -> BadgeColor {
    match how {
        MeasureHow::Measured => BadgeColor::Success,
        MeasureHow::Estimated => BadgeColor::Informative,
        MeasureHow::NotMeasured => BadgeColor::Subtle,
        MeasureHow::Failed => BadgeColor::Warning,
    }
}

fn num_value(n: Option<f64>) -> orbital_data::DataValue {
    n.map_or(
        orbital_data::DataValue::Null,
        orbital_data::DataValue::Number,
    )
}

fn number(record: &orbital_data::DataRecord, field: &str) -> Option<f64> {
    match record.get(field) {
        Some(orbital_data::DataValue::Number(n)) => Some(*n),
        _ => None,
    }
}

fn text(record: &orbital_data::DataRecord, field: &str) -> String {
    match record.get(field) {
        Some(orbital_data::DataValue::Text(s) | orbital_data::DataValue::Category(s)) => s.clone(),
        _ => String::new(),
    }
}

#[allow(clippy::cast_precision_loss)] // Display only: byte and row counts well under 2^53.
fn schema_record(row: &SchemaRow, currency: &str) -> DataTableRowModel {
    use orbital_data::DataValue;
    let measured = matches!(row.how, MeasureHow::Measured | MeasureHow::Estimated);
    let values = [
        ("schema", DataValue::Text(row.schema.clone())),
        ("rows", num_value(row.rows.map(|n| n as f64))),
        (
            "size",
            num_value(row.bytes.filter(|_| measured).map(|n| n as f64)),
        ),
        (
            "index_bytes",
            num_value(row.index_bytes.filter(|_| measured).map(|n| n as f64)),
        ),
        ("how", DataValue::Category(how_label(row.how).to_string())),
        ("share", num_value(row.share.filter(|_| measured))),
        ("cost", num_value(row.cost.filter(|_| measured))),
        ("currency", DataValue::Text(currency.to_string())),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    DataTableRowModel::new(orbital_data::DataRecord::new(row.schema.clone(), values))
}

#[allow(clippy::cast_possible_truncation)] // Values came from i64 byte counts.
fn schema_columns() -> Vec<DataTableColumnDef> {
    use std::sync::Arc;
    vec![
        DataTableColumnDef::new("schema", "Schema").with_cell_view(Arc::new(|r| {
            let name = text(&r, "schema");
            let href = valence_backend::valence_schema_path(&name);
            view! { <Link href=href>{name}</Link> }.into_any()
        })),
        DataTableColumnDef::new("rows", "Rows")
            .with_align(CellAlign::Right)
            .with_cell_view(Arc::new(|r| {
                number(&r, "rows")
                    .map_or_else(|| "—".to_string(), |n| format_count(n as i64))
                    .into_any()
            })),
        DataTableColumnDef::new("size", "Size")
            .with_align(CellAlign::Right)
            .with_cell_view(Arc::new(|r| match number(&r, "size") {
                Some(b) => {
                    let idx = number(&r, "index_bytes")
                        .map(|i| format!(" ({} indexes)", format_bytes(i as i64)));
                    view! { <span>{format_bytes(b as i64)}<Caption1>{idx}</Caption1></span> }
                        .into_any()
                }
                None => "—".into_any(),
            })),
        DataTableColumnDef::new("how", "How").with_cell_view(Arc::new(|r| {
            let label = text(&r, "how");
            let how = [
                MeasureHow::Measured,
                MeasureHow::Estimated,
                MeasureHow::NotMeasured,
                MeasureHow::Failed,
            ]
            .into_iter()
            .find(|h| how_label(*h) == label)
            .unwrap_or(MeasureHow::NotMeasured);
            view! {
                <Badge appearance=BadgeAppearance::Tint color=how_color(how)>{label}</Badge>
            }
            .into_any()
        })),
        DataTableColumnDef::new("share", "Share").with_cell_view(Arc::new(|r| {
            match number(&r, "share") {
                Some(share) => view! {
                    <Flex vertical=true gap=FlexGap::Small>
                        <Caption1>{format_share(share)}</Caption1>
                        <ProgressBar value=share />
                    </Flex>
                }
                .into_any(),
                None => "—".into_any(),
            }
        })),
        DataTableColumnDef::new("cost", "Cost a month")
            .with_align(CellAlign::Right)
            .with_cell_view(Arc::new(|r| {
                let currency = text(&r, "currency");
                number(&r, "cost")
                    .map_or_else(|| "—".to_string(), |c| format_cost(c, &currency))
                    .into_any()
            })),
    ]
}

/// The price's currency, or empty with no price (every cost is `None` then).
pub(crate) fn price_currency(price: &PriceState) -> String {
    match price {
        PriceState::Set { currency, .. } => currency.clone(),
        PriceState::Unset => String::new(),
    }
}

#[component]
fn SchemaTableCard(schemas: Vec<SchemaRow>, currency: String) -> impl IntoView {
    let rows = RwSignal::new(
        schemas
            .iter()
            .map(|r| schema_record(r, &currency))
            .collect::<Vec<_>>(),
    );
    view! {
        <Card>
            <CardHeader><Subtitle1>"By schema"</Subtitle1></CardHeader>
            <CardContent>
                <div data-testid="storage-schema-table">
                    <DataTable
                        data_source=DataTableSource::client_rw(rows)
                        paging=PagingMode::None
                        columns=schema_columns()
                        sortable=true
                        toolbar_config=DataTableToolbarConfig {
                            quick_search: true,
                            filter_panel: false,
                            column_picker: false,
                            pivot: false,
                            export_menu: true,
                        }
                    >
                        <DataTableEmptyView slot>
                            <MessageBar intent=MessageBarIntent::Info>"No schemas registered."</MessageBar>
                        </DataTableEmptyView>
                    </DataTable>
                </div>
            </CardContent>
        </Card>
    }
}

// ---------------------------------------------------------------------------------------------
// Last 30 days
// ---------------------------------------------------------------------------------------------

/// "Up 420 MB in 30 days." from the oldest and newest measured points.
pub(crate) fn history_change(points: &[valence_backend::storage::HistoryPoint]) -> Option<i64> {
    let sized: Vec<i64> = points.iter().filter_map(|p| p.bytes).collect();
    match (sized.first(), sized.last()) {
        (Some(first), Some(last)) if sized.len() > 1 => Some(last - first),
        _ => None,
    }
}

fn change_sentence(delta: i64, days: usize) -> String {
    let days = format!("{days} {}", plural_usize(days, "day", "days"));
    match delta.signum() {
        1 => format!("Up {} in {days}.", format_bytes(delta)),
        -1 => format!("Down {} in {days}.", format_bytes(-delta)),
        _ => format!("No change in {days}."),
    }
}

#[component]
fn HistoryCard(history: HistoryState, reload: Callback<()>) -> impl IntoView {
    let body = match history {
        HistoryState::Points(points) if !points.is_empty() => {
            let categories: Vec<String> = points
                .iter()
                .map(|p| p.measured_at.format("%b %-d").to_string())
                .collect();
            let data: Vec<f64> = points
                .iter()
                .map(|p| p.bytes.map_or(f64::NAN, bytes_to_gb))
                .collect();
            let series = vec![orbital_charts::SeriesDef {
                id: "size".into(),
                label: Some("Database size (GB)".into()),
                data: Some(data),
                chart_type: Some(orbital_charts::ChartType::Area),
                area: Some(true),
                connect_nulls: Some(true),
                ..Default::default()
            }];
            let x_axis = vec![orbital_charts::AxisDef {
                id: "x".into(),
                scale_type: orbital_charts::ScaleType::Band,
                data: Some(categories),
                ..Default::default()
            }];
            let caption = history_change(&points).map(|d| change_sentence(d, points.len()));
            view! {
                <div data-testid="storage-history-chart">
                    <Flex vertical=true gap=FlexGap::Small>
                        <orbital_charts::AreaChart series=series x_axis=x_axis height=200.0 />
                        <Caption1>{caption}</Caption1>
                    </Flex>
                </div>
            }
            .into_any()
        }
        HistoryState::Points(_) | HistoryState::NoneYet => view! {
            <div data-testid="storage-history-empty">
                <EmptyState
                    message="No history yet"
                    description="Each daily run adds a point. The chart fills in over the next days."
                    icon=icondata::AiAreaChartOutlined
                />
            </div>
        }
        .into_any(),
        HistoryState::Down => view! {
            <div data-testid="storage-history-down">
                <MessageBar intent=MessageBarIntent::Warning>
                    <MessageBarBody>
                        <MessageBarTitle>"History isn't available right now"</MessageBarTitle>
                        "Spectra didn't answer. The chart comes back when Spectra does."
                    </MessageBarBody>
                    <MessageBarActions>
                        <Button on_click=Callback::new(move |_| reload.run(()))>"Try again"</Button>
                    </MessageBarActions>
                </MessageBar>
            </div>
        }
        .into_any(),
    };
    view! {
        <Card>
            <CardHeader><Subtitle1>"Last 30 days"</Subtitle1></CardHeader>
            <CardContent>{body}</CardContent>
        </Card>
    }
}

// ---------------------------------------------------------------------------------------------
// Biggest owners
// ---------------------------------------------------------------------------------------------

fn owner_label(o: &OwnerTotal) -> String {
    match o.owner_kind.as_str() {
        "user" => o.owner_id.clone(),
        "service_user" => format!("{} (service user)", o.owner_id),
        kind => format!("{} ({kind})", o.owner_id),
    }
}

#[allow(clippy::cast_precision_loss)] // Display only: counts well under 2^53.
fn owner_record(o: &OwnerTotal, currency: &str) -> DataTableRowModel {
    use orbital_data::DataValue;
    let values = [
        ("owner", DataValue::Text(owner_label(o))),
        ("rows", DataValue::Number(o.rows as f64)),
        ("about", DataValue::Number(o.est_bytes as f64)),
        ("cost", num_value(o.cost)),
        ("currency", DataValue::Text(currency.to_string())),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    DataTableRowModel::new(orbital_data::DataRecord::new(
        format!("{}:{}", o.owner_kind, o.owner_id),
        values,
    ))
}

#[allow(clippy::cast_possible_truncation)] // Values came from i64 counts.
fn owner_columns() -> Vec<DataTableColumnDef> {
    use std::sync::Arc;
    vec![
        DataTableColumnDef::new("owner", "Owner"),
        DataTableColumnDef::new("rows", "Rows")
            .with_align(CellAlign::Right)
            .with_cell_view(Arc::new(|r| {
                number(&r, "rows")
                    .map_or_else(|| "—".to_string(), |n| format_count(n as i64))
                    .into_any()
            })),
        DataTableColumnDef::new("about", "About")
            .with_align(CellAlign::Right)
            .with_cell_view(Arc::new(|r| {
                number(&r, "about")
                    .map_or_else(|| "—".to_string(), |n| format_bytes(n as i64))
                    .into_any()
            })),
        DataTableColumnDef::new("cost", "Cost a month")
            .with_align(CellAlign::Right)
            .with_cell_view(Arc::new(|r| {
                let currency = text(&r, "currency");
                number(&r, "cost")
                    .map_or_else(|| "—".to_string(), |c| format_cost(c, &currency))
                    .into_any()
            })),
    ]
}

#[component]
fn OwnersCard(owners: Vec<OwnerTotal>, price: PriceState) -> impl IntoView {
    let currency = price_currency(&price);
    let body = if owners.is_empty() {
        view! {
            <EmptyState
                message="No owners measured yet"
                description="The daily run counts each owner's rows. They show here after it runs."
                icon=icondata::AiTeamOutlined
            />
        }
        .into_any()
    } else {
        let rows = RwSignal::new(
            owners
                .iter()
                .map(|o| owner_record(o, &currency))
                .collect::<Vec<_>>(),
        );
        view! {
            <DataTable
                data_source=DataTableSource::client_rw(rows)
                paging=PagingMode::None
                columns=owner_columns()
                sortable=true
                toolbar_config=DataTableToolbarConfig {
                    quick_search: false,
                    filter_panel: false,
                    column_picker: false,
                    pivot: false,
                    export_menu: false,
                }
            />
        }
        .into_any()
    };
    view! {
        <Card>
            <CardHeader><Subtitle1>"Biggest owners"</Subtitle1></CardHeader>
            <CardContent>
                <div data-testid="storage-owners">
                    <Flex vertical=true gap=FlexGap::Small>
                        {body}
                        <Caption1>"Each owner's rows times the schema's average row size, so always an estimate. Members see only their own."</Caption1>
                    </Flex>
                </div>
            </CardContent>
        </Card>
    }
}

// ---------------------------------------------------------------------------------------------
// Daily storage run
// ---------------------------------------------------------------------------------------------

/// Status badge for the run card.
fn run_status(
    size: &SizeState,
    has_host: bool,
    now: chrono::DateTime<chrono::Utc>,
) -> (String, BadgeColor) {
    match size {
        _ if !has_host => ("Not scheduled".to_string(), BadgeColor::Subtle),
        SizeState::Measured { .. } => ("Healthy".to_string(), BadgeColor::Success),
        SizeState::Stale { measured_at, .. } => {
            let days = age_days(*measured_at, now);
            (
                format!("Sizes {days} {} old", plural(days, "day", "days")),
                BadgeColor::Warning,
            )
        }
        SizeState::NotMeasured => ("Not run yet".to_string(), BadgeColor::Informative),
        SizeState::Unavailable => ("Unknown".to_string(), BadgeColor::Subtle),
    }
}

/// Whole days since `at`, at least one.
pub(crate) fn age_days(
    at: chrono::DateTime<chrono::Utc>,
    now: chrono::DateTime<chrono::Utc>,
) -> i64 {
    (now - at).num_days().max(1)
}

#[component]
fn RunField(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <Flex vertical=true gap=FlexGap::Small>
            <Caption1Strong>{label}</Caption1Strong>
            <Body1>{children()}</Body1>
        </Flex>
    }
}

#[component]
fn RunCard(site: SiteStorage, host: Option<StorageRunHost>, reload: Callback<()>) -> impl IntoView {
    let has_host = host.is_some();
    let (status, color) = run_status(&site.view.size, has_host, chrono::Utc::now());
    let measured_schemas = site
        .view
        .schemas
        .iter()
        .filter(|s| matches!(s.how, MeasureHow::Measured | MeasureHow::Estimated))
        .count();
    let last_run = match site.measured_at {
        Some(at) => view! {
            <Flex gap=FlexGap::Small wrap=FlexWrap::Wrap>
                <Timestamp value=at />
                <Caption1>
                    {format!("{measured_schemas} {} measured", plural_usize(measured_schemas, "schema", "schemas"))}
                </Caption1>
            </Flex>
        }
        .into_any(),
        None => "Not run yet".into_any(),
    };
    let schedule = if has_host {
        "Every day at 3:20 AM"
    } else {
        "Not scheduled. Chronon isn't running on this host, so nothing measures storage."
    };

    let started = RwSignal::new(None::<Result<String, String>>);
    let running = RwSignal::new(false);
    let run_now = Callback::new(move |_| {
        running.set(true);
        leptos::task::spawn_local_scoped(async move {
            let result = run_storage_now().await.map_err(|e| e.to_string());
            running.set(false);
            started.set(Some(result));
        });
    });

    let actions = host.map(|h| {
        view! {
                <Flex gap=FlexGap::Small>
                    <div data-testid="storage-run-now">
                        <Button
                            appearance=ButtonAppearance::Secondary
                            loading=Signal::from(running)
                            disabled=Signal::from(running)
                            on_click=run_now
                        >
                            "Run now"
                        </Button>
                    </div>
                    <div data-testid="storage-open-chronon">
                        <Link href=h.chronon_url>"Open in Chronon"</Link>
                    </div>
                </Flex>
        }
    });

    view! {
        <Card>
            <CardHeader>
                <Subtitle1>"Daily storage run"</Subtitle1>
                <CardHeaderAction slot>{actions}</CardHeaderAction>
            </CardHeader>
            <CardContent>
                <div data-testid="storage-run-card">
                    <Flex vertical=true gap=FlexGap::Medium>
                        {move || started.get().map(|r| match r {
                            Ok(run_id) => view! {
                                <div data-testid="storage-run-started">
                                    <MessageBar intent=MessageBarIntent::Success>
                                        <MessageBarBody>
                                            {format!("Started run {run_id}. Sizes update when it finishes.")}
                                        </MessageBarBody>
                                        <MessageBarActions>
                                            <Button on_click=Callback::new(move |_| reload.run(()))>"Refresh"</Button>
                                        </MessageBarActions>
                                    </MessageBar>
                                </div>
                            }.into_any(),
                            Err(e) => view! {
                                <div data-testid="storage-run-failed">
                                    <MessageBar intent=MessageBarIntent::Error>{e}</MessageBar>
                                </div>
                            }.into_any(),
                        })}
                        <RunField label="Job">{STORAGE_DAILY_JOB}</RunField>
                        <RunField label="Status">
                            <span data-testid="storage-run-status">
                                <Badge appearance=BadgeAppearance::Tint color=color>{status}</Badge>
                            </span>
                        </RunField>
                        <RunField label="Schedule">{schedule}</RunField>
                        <RunField label="Last run">{last_run}</RunField>
                        <RunField label="Stored in">
                            "Spectra tables valence_storage_schema_daily and valence_storage_owner_daily, kept 400 days"
                        </RunField>
                    </Flex>
                </div>
            </CardContent>
        </Card>
    }
}

// ---------------------------------------------------------------------------------------------
// How this is worked out
// ---------------------------------------------------------------------------------------------

/// "3.8 GB × 2 copies × $0.115 = $0.88 a month", or what's missing for it.
pub(crate) fn arithmetic(bytes: Option<i64>, copies: i64, price: Option<(f64, &str)>) -> String {
    match (bytes, price) {
        (Some(b), Some((per_gb, currency))) => {
            let cost = bytes_to_gb(b) * per_gb * copies_f64(copies);
            format!(
                "{} × {copies} {} × {} = {} a month",
                format_bytes(b),
                plural(copies, "copy", "copies"),
                format_price(per_gb, currency),
                format_cost(cost, currency),
            )
        }
        (None, Some(_)) => "Needs a size.".to_string(),
        (Some(_), None) => "Needs a price.".to_string(),
        (None, None) => "Needs a size and a price.".to_string(),
    }
}

fn copies_sentence(copies: CopiesSource) -> String {
    match copies {
        CopiesSource::Reported(n) => format!(
            "{n}: the primary and {} the database reports.",
            match n - 1 {
                0 => "no replicas".to_string(),
                1 => "one replica".to_string(),
                r => format!("{r} replicas"),
            }
        ),
        CopiesSource::Set(n) => format!("{n}, set by a site owner."),
        CopiesSource::Assumed => "Counted as 1. Valence can't see replicas from this connection, and no site owner has set it.".to_string(),
    }
}

#[component]
fn HowCard(site: SiteStorage, open_settings: Callback<()>) -> impl IntoView {
    let v = &site.view;
    let size = match &v.size {
        SizeState::Measured { measured_at, .. } if any_estimated(&v.schemas) => {
            let at = *measured_at;
            view! {
                "This database can't report a size per table, so each schema is its rows times the average size of sampled rows. Measured "
                <Timestamp value=at />"."
            }
            .into_any()
        }
        SizeState::Measured { measured_at, .. } => {
            let at = *measured_at;
            view! { "The database reports each table's size and its indexes. Measured " <Timestamp value=at />"." }.into_any()
        }
        SizeState::Stale { measured_at, .. } => {
            let at = *measured_at;
            view! { "Last measured " <Timestamp value=at />". The daily run hasn't measured since then." }.into_any()
        }
        SizeState::NotMeasured => {
            "Not measured yet. Rows are counted live; sizes come with the first daily run."
                .into_any()
        }
        SizeState::Unavailable => {
            "Spectra didn't answer, so sizes are blank and rows are counted live.".into_any()
        }
    };
    let price = match &v.price {
        PriceState::Set {
            per_gb_month,
            currency,
        } => format!(
            "{} per GB each month, set by a site owner.",
            format_price(*per_gb_month, currency)
        ),
        PriceState::Unset => "Not set, so the page shows sizes only.".to_string(),
    };
    let bytes = v.totals.bytes.filter(|_| has_sizes(&v.size));
    let price_pair = match &v.price {
        PriceState::Set {
            per_gb_month,
            currency,
        } => Some((*per_gb_month, currency.as_str())),
        PriceState::Unset => None,
    };
    let worked_out = arithmetic(bytes, v.copies.count(), price_pair);
    let copies = copies_sentence(v.copies);

    view! {
        <Card>
            <CardHeader>
                <Subtitle1>"How this is worked out"</Subtitle1>
                <CardHeaderAction slot>
                    <div data-testid="storage-change-settings">
                        <Button appearance=ButtonAppearance::Secondary on_click=Callback::new(move |_| open_settings.run(()))>
                            "Change settings"
                        </Button>
                    </div>
                </CardHeaderAction>
            </CardHeader>
            <CardContent>
                <div data-testid="storage-how-card">
                    <Flex vertical=true gap=FlexGap::Medium>
                        <RunField label="Size">{size}</RunField>
                        <RunField label="Copies kept">{copies}</RunField>
                        <RunField label="Price">{price}</RunField>
                        <RunField label="Worked out">
                            <span data-testid="storage-worked-out">{worked_out}</span>
                        </RunField>
                        <Caption1>"An estimate, not a bill. Backups, logs and free space inside the database aren't counted."</Caption1>
                    </Flex>
                </div>
            </CardContent>
        </Card>
    }
}

// ---------------------------------------------------------------------------------------------
// Formatting
// ---------------------------------------------------------------------------------------------

pub(crate) fn plural(n: i64, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 {
        one
    } else {
        many
    }
}

fn plural_usize(n: usize, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 {
        one
    } else {
        many
    }
}

#[allow(clippy::cast_precision_loss)] // Display only.
fn copies_f64(n: i64) -> f64 {
    n as f64
}

#[allow(clippy::cast_precision_loss)] // Display only.
pub(crate) fn bytes_to_gb(bytes: i64) -> f64 {
    bytes as f64 / BYTES_PER_GB
}

/// Decimal units, as prices are quoted: `84.2 KB`, `900 MB`, `3.8 GB`.
#[allow(clippy::cast_precision_loss)] // Display only.
pub(crate) fn format_bytes(bytes: i64) -> String {
    const UNITS: [&str; 5] = ["KB", "MB", "GB", "TB", "PB"];
    if bytes.unsigned_abs() < 1000 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = "B";
    for u in UNITS {
        value /= 1000.0;
        unit = u;
        if value.abs() < 1000.0 {
            break;
        }
    }
    if value.abs() < 100.0 {
        format!("{value:.1} {unit}")
    } else {
        format!("{value:.0} {unit}")
    }
}

/// `1,426,780`.
pub(crate) fn format_count(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

fn currency_symbol(currency: &str) -> Option<&'static str> {
    match currency {
        "USD" => Some("$"),
        "EUR" => Some("€"),
        "GBP" => Some("£"),
        _ => None,
    }
}

fn money(amount: f64, decimals: usize, currency: &str) -> String {
    match currency_symbol(currency) {
        Some(sym) => format!("{sym}{amount:.decimals$}"),
        None if currency.is_empty() => format!("{amount:.decimals$}"),
        None => format!("{amount:.decimals$} {currency}"),
    }
}

/// A monthly cost: `$0.88`, or `under $0.01`.
pub(crate) fn format_cost(cost: f64, currency: &str) -> String {
    if cost > 0.0 && cost < 0.01 {
        format!("under {}", money(0.01, 2, currency))
    } else {
        money(cost, 2, currency)
    }
}

/// A price per GB, with up to three decimals: `$0.115`, `$0.10`.
pub(crate) fn format_price(price: f64, currency: &str) -> String {
    let thousandths = (price * 1000.0).round();
    let decimals = if (thousandths % 10.0).abs() > f64::EPSILON {
        3
    } else {
        2
    };
    money(price, decimals, currency)
}

fn format_share(share: f64) -> String {
    format!("{:.0}%", share * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone, Utc};

    #[test]
    fn bytes_use_decimal_units_like_the_mock() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(84_200), "84.2 KB");
        assert_eq!(format_bytes(900_000), "900 KB");
        assert_eq!(format_bytes(13_900_000), "13.9 MB");
        assert_eq!(format_bytes(99_000_000), "99.0 MB");
        assert_eq!(format_bytes(570_000_000), "570 MB");
        assert_eq!(format_bytes(3_800_000_000), "3.8 GB");
        assert_eq!(format_bytes(-420_000_000), "-420 MB");
    }

    #[test]
    fn counts_have_thousands_separators() {
        assert_eq!(format_count(0), "0");
        assert_eq!(format_count(999), "999");
        assert_eq!(format_count(1_426_780), "1,426,780");
        assert_eq!(format_count(-4_120), "-4,120");
    }

    #[test]
    fn costs_round_to_cents_and_floor_at_a_cent() {
        assert_eq!(format_cost(0.88, "USD"), "$0.88");
        assert_eq!(format_cost(0.004, "USD"), "under $0.01");
        assert_eq!(format_cost(0.0, "USD"), "$0.00");
        assert_eq!(format_cost(1.5, "CHF"), "1.50 CHF");
        assert_eq!(format_price(0.115, "USD"), "$0.115");
        assert_eq!(format_price(0.1, "USD"), "$0.10");
    }

    #[test]
    fn arithmetic_names_what_is_missing() {
        assert_eq!(
            arithmetic(Some(3_800_000_000), 2, Some((0.115, "USD"))),
            "3.8 GB × 2 copies × $0.115 = $0.87 a month"
        );
        assert_eq!(
            arithmetic(Some(1_000_000_000), 1, Some((0.1, "USD"))),
            "1.0 GB × 1 copy × $0.10 = $0.10 a month"
        );
        assert_eq!(arithmetic(None, 2, Some((0.1, "USD"))), "Needs a size.");
        assert_eq!(arithmetic(Some(1), 2, None), "Needs a price.");
        assert_eq!(arithmetic(None, 1, None), "Needs a size and a price.");
    }

    #[test]
    fn copies_sentence_names_the_source() {
        assert_eq!(
            copies_sentence(CopiesSource::Reported(2)),
            "2: the primary and one replica the database reports."
        );
        assert_eq!(
            copies_sentence(CopiesSource::Set(3)),
            "3, set by a site owner."
        );
        assert!(copies_sentence(CopiesSource::Assumed).starts_with("Counted as 1."));
    }

    #[test]
    fn run_status_without_a_host_is_not_scheduled() {
        let now = Utc.with_ymd_and_hms(2026, 11, 24, 12, 0, 0).unwrap();
        let measured = SizeState::Measured {
            ds: "2026-11-24".into(),
            measured_at: now - Duration::hours(2),
        };
        assert_eq!(run_status(&measured, false, now).0, "Not scheduled");
        assert_eq!(run_status(&measured, true, now).0, "Healthy");
        assert_eq!(
            run_status(&SizeState::NotMeasured, true, now).0,
            "Not run yet"
        );
        let stale = SizeState::Stale {
            ds: "2026-11-21".into(),
            measured_at: now - Duration::days(3),
        };
        assert_eq!(run_status(&stale, true, now).0, "Sizes 3 days old");
    }

    #[test]
    fn history_change_compares_first_and_last_sized_points() {
        let at = Utc.with_ymd_and_hms(2026, 11, 1, 3, 20, 0).unwrap();
        let point = |bytes| valence_backend::storage::HistoryPoint {
            ds: String::new(),
            measured_at: at,
            rows: 0,
            bytes,
            cost: None,
        };
        assert_eq!(history_change(&[point(Some(100))]), None);
        assert_eq!(
            history_change(&[point(Some(100)), point(None), point(Some(520))]),
            Some(420)
        );
        assert_eq!(change_sentence(420_000_000, 30), "Up 420 MB in 30 days.");
        assert_eq!(change_sentence(-5_000, 2), "Down 5.0 KB in 2 days.");
        assert_eq!(change_sentence(0, 1), "No change in 1 day.");
    }

    #[test]
    fn permission_denied_matches_the_gate_payload() {
        assert!(is_permission_denied(&ServerFnError::new(
            "permission_denied::ValenceAdmin"
        )));
        assert!(!is_permission_denied(&ServerFnError::new("io: boom")));
    }
}
