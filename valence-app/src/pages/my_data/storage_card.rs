//! Your storage: what the member's records take up, by schema, on Your data.
//!
//! The formatters here are shared with the dashboard's one-line Your storage card.

use chrono::{DateTime, Duration, NaiveTime, Utc};
use leptos::prelude::*;
use orbital::components::{
    AutoGrid, Body1, Caption1, Card, CardContent, CardHeader, Flex, FlexGap, List, ListItem,
    MessageBar, MessageBarBody, MessageBarIntent, Skeleton, SkeletonItem, SpacingSize, StatCard,
    Subtitle1, Table, TableBody, TableCell, TableHeader, TableHeaderCell, TableRow, Timestamp,
};
use orbital::primitives::{use_breakpoint_down, Breakpoint};
use valence_backend::storage::{CopiesSource, MyStorageView, PriceState, SchemaRow, SizeState};

use crate::server::get_my_storage;

/// The daily run starts at 3:20 AM UTC.
const RUN_HOUR: u32 = 3;
const RUN_MINUTE: u32 = 20;

/// Shown in the Size column until a run has measured the schema.
const NOT_MEASURED_SIZE: &str = "After the first run";

/// A byte count in decimal units: "840 B", "3.7 KB", "84 KB", "1.2 MB".
pub fn format_bytes(bytes: i64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let bytes = bytes.max(0);
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    #[allow(clippy::cast_precision_loss)] // sizes stay far below 2^53
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if value < 10.0 {
        let text = format!("{value:.1}");
        let text = text.strip_suffix(".0").unwrap_or(&text);
        format!("{text} {}", UNITS[unit])
    } else {
        format!("{value:.0} {}", UNITS[unit])
    }
}

fn currency_prefix(currency: &str) -> String {
    match currency {
        "USD" => "$".to_string(),
        "EUR" => "€".to_string(),
        "GBP" => "£".to_string(),
        other => format!("{other} "),
    }
}

/// A monthly cost: "$0.42", or "under $0.01" below a cent.
pub fn format_cost(cost: f64, currency: &str) -> String {
    let prefix = currency_prefix(currency);
    if cost < 0.01 {
        format!("under {prefix}0.01")
    } else {
        format!("{prefix}{cost:.2}")
    }
}

/// The monthly cost the view shows, when a price is set and sizes are known.
pub fn cost_label(view: &MyStorageView) -> Option<String> {
    match (&view.price, view.totals.cost) {
        (PriceState::Set { currency, .. }, Some(cost)) => Some(format_cost(cost, currency)),
        _ => None,
    }
}

/// "3.7 KB a record on average", or a dash when the average isn't known.
pub fn avg_label(row: &SchemaRow) -> String {
    row.avg_row_bytes.map_or_else(
        || "—".to_string(),
        |b| format!("{} a record on average", format_bytes(b)),
    )
}

/// Records counted across the member's schemas.
pub fn total_records(view: &MyStorageView) -> i64 {
    view.schemas.iter().filter_map(|r| r.rows).sum()
}

fn records_noun(n: i64) -> &'static str {
    if n == 1 {
        "record"
    } else {
        "records"
    }
}

/// The next 3:20 AM UTC after `now`, when the daily run starts.
pub fn next_run_after(now: DateTime<Utc>) -> DateTime<Utc> {
    let at = NaiveTime::from_hms_opt(RUN_HOUR, RUN_MINUTE, 0).unwrap_or(NaiveTime::MIN);
    let today = now.date_naive().and_time(at).and_utc();
    if today > now {
        today
    } else {
        today + Duration::days(1)
    }
}

/// "Your N records are counted, but their size isn't known yet." without the run time.
pub fn not_measured_sentence(records: i64) -> String {
    let (verb, noun) = if records == 1 {
        ("is", "record")
    } else {
        ("are", "records")
    };
    if records == 1 {
        format!("Your {records} {noun} {verb} counted, but its size isn't known yet.")
    } else {
        format!("Your {records} {noun} {verb} counted, but their size isn't known yet.")
    }
}

/// "3 copies" or "1 copy assumed".
pub fn copies_label(copies: CopiesSource) -> String {
    match copies {
        CopiesSource::Reported(n) | CopiesSource::Set(n) if n == 1 => "1 copy".to_string(),
        CopiesSource::Reported(n) | CopiesSource::Set(n) => format!("{n} copies"),
        CopiesSource::Assumed => "1 copy assumed".to_string(),
    }
}

/// "at $0.023 a GB each month" when a price is set.
fn price_clause(price: &PriceState) -> Option<String> {
    match price {
        PriceState::Set {
            per_gb_month,
            currency,
        } => Some(format!(
            "{}{per_gb_month} a GB each month",
            currency_prefix(currency)
        )),
        PriceState::Unset => None,
    }
}

/// The sentence that opens the dashboard card, "About 84 KB, which costs the site under
/// $0.01 a month.", or the not-measured form.
pub fn dashboard_sentence(view: &MyStorageView) -> String {
    match (&view.size, view.totals.bytes) {
        (SizeState::Measured { .. } | SizeState::Stale { .. }, Some(bytes)) => {
            let size = format_bytes(bytes);
            match cost_label(view) {
                Some(cost) => format!("About {size}, which costs the site {cost} a month."),
                None => format!("About {size}."),
            }
        }
        _ => not_measured_sentence(total_records(view)),
    }
}

/// Your storage card on Your data. Loads its own data, so a slow or failing read never
/// holds up the rest of the page.
#[component]
pub fn MyDataStorageCard() -> impl IntoView {
    let res = Resource::new(|| (), |_| async move { get_my_storage().await });

    view! {
        <div id="valence-my-data-storage" data-testid="my-data-storage">
            <Card>
                <CardHeader>
                    <Subtitle1>"Your storage"</Subtitle1>
                </CardHeader>
                <CardContent>
                    <Transition fallback=move || view! { <StorageSkeleton /> }>
                        {move || res.get().map(|r| match r {
                            Ok(view) => view! { <StorageBody view=view /> }.into_any(),
                            Err(_) => view! {
                                <div data-testid="my-data-storage-error">
                                    <MessageBar intent=MessageBarIntent::Error>
                                        <MessageBarBody>
                                            "Valence couldn't work out your storage. Your data is unchanged."
                                        </MessageBarBody>
                                    </MessageBar>
                                </div>
                            }.into_any(),
                        })}
                    </Transition>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
fn StorageSkeleton() -> impl IntoView {
    view! {
        <div data-testid="my-data-storage-loading">
            <Skeleton><SkeletonItem /><SkeletonItem /></Skeleton>
        </div>
    }
}

#[component]
fn StorageBody(view: MyStorageView) -> impl IntoView {
    let measured_at = match &view.size {
        SizeState::Measured { measured_at, .. } | SizeState::Stale { measured_at, .. } => {
            Some(*measured_at)
        }
        SizeState::NotMeasured | SizeState::Unavailable => None,
    };
    match measured_at {
        Some(at) => view! { <MeasuredStorage view=view measured_at=at /> }.into_any(),
        None => view! { <UnmeasuredStorage view=view /> }.into_any(),
    }
}

/// Sizes from a daily run: the stat cards, the by-schema table and the estimate caption.
#[component]
fn MeasuredStorage(view: MyStorageView, measured_at: DateTime<Utc>) -> impl IntoView {
    let stale = matches!(view.size, SizeState::Stale { .. });
    let about = view
        .totals
        .bytes
        .map_or_else(|| "—".to_string(), format_bytes);
    let cost = cost_label(&view);
    let copies = copies_label(view.copies);
    let price = price_clause(&view.price);
    let rows: Vec<(String, String, String, String)> = view
        .schemas
        .iter()
        .map(|r| {
            (
                r.schema.clone(),
                r.rows.map_or_else(|| "—".to_string(), |n| n.to_string()),
                r.bytes.map_or_else(|| "—".to_string(), format_bytes),
                avg_label(r),
            )
        })
        .collect();

    view! {
        <Flex vertical=true gap=SpacingSize::Size160.flex_gap()>
            <div data-testid="my-data-storage-stats">
                <AutoGrid min="220px" gap=SpacingSize::Size160>
                    <StatCard label="About (size)" value=Signal::derive(move || about.clone()) />
                    {cost.map(|cost| view! {
                        <StatCard label="Cost a month" value=Signal::derive(move || cost.clone()) />
                    })}
                </AutoGrid>
            </div>
            <StorageTable rows=rows />
            <div data-testid="my-data-storage-caption">
                <Caption1>
                    "An estimate: your records times each schema's average record size, measured "
                    {stale.then_some("from ")}
                    <Timestamp value=measured_at />
                    {format!(". Counted as {copies}")}
                    {price.map(|p| format!(" at {p}"))}
                    "."
                </Caption1>
            </div>
        </Flex>
    }
}

/// No run to read from: the live counts and when the first run is due.
#[component]
fn UnmeasuredStorage(view: MyStorageView) -> impl IntoView {
    let unavailable = matches!(view.size, SizeState::Unavailable);
    let sentence = not_measured_sentence(total_records(&view));
    let next_run = next_run_after(Utc::now());
    let rows: Vec<(String, String, String, String)> = view
        .schemas
        .iter()
        .map(|r| {
            (
                r.schema.clone(),
                r.rows.map_or_else(|| "—".to_string(), |n| n.to_string()),
                if unavailable {
                    "—".to_string()
                } else {
                    NOT_MEASURED_SIZE.to_string()
                },
                "—".to_string(),
            )
        })
        .collect();

    view! {
        <Flex vertical=true gap=SpacingSize::Size160.flex_gap()>
            <div data-testid="my-data-storage-not-measured">
                <Body1>
                    {sentence}
                    {if unavailable {
                        " Valence can't read its size history right now.".to_string()
                    } else {
                        " The next run is ".to_string()
                    }}
                    {(!unavailable).then(|| view! { <Timestamp value=next_run /> })}
                    {(!unavailable).then_some(".")}
                </Body1>
            </div>
            <StorageTable rows=rows />
        </Flex>
    }
}

/// Schema, Records, Size and Worked out from: a table, or a list below the Md breakpoint.
#[component]
fn StorageTable(rows: Vec<(String, String, String, String)>) -> impl IntoView {
    let compact = use_breakpoint_down(Breakpoint::Md);

    move || {
        let rows = rows.clone();
        if compact.get() {
            view! {
                <div data-testid="my-data-storage-list">
                    <List>
                        {rows.into_iter().map(|(schema, records, size, worked)| view! {
                            <ListItem>
                                <Flex vertical=true gap=FlexGap::Small>
                                    <Body1>{format!("{schema} · {records} · {size}")}</Body1>
                                    <Caption1>{worked}</Caption1>
                                </Flex>
                            </ListItem>
                        }).collect_view()}
                    </List>
                </div>
            }
            .into_any()
        } else {
            view! {
                <div data-testid="my-data-storage-table">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHeaderCell>"Schema"</TableHeaderCell>
                                <TableHeaderCell>"Records"</TableHeaderCell>
                                <TableHeaderCell>"Size"</TableHeaderCell>
                                <TableHeaderCell>"Worked out from"</TableHeaderCell>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {rows.into_iter().map(|(schema, records, size, worked)| view! {
                                <TableRow>
                                    <TableCell><Body1>{schema}</Body1></TableCell>
                                    <TableCell><Body1>{records}</Body1></TableCell>
                                    <TableCell><Body1>{size}</Body1></TableCell>
                                    <TableCell><Body1>{worked}</Body1></TableCell>
                                </TableRow>
                            }).collect_view()}
                        </TableBody>
                    </Table>
                </div>
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use chrono::TimeZone;
    use valence_backend::storage::{MeasureHow, StorageTotals};

    use super::*;

    fn view(size: SizeState, bytes: Option<i64>, cost: Option<f64>) -> MyStorageView {
        let price = if cost.is_some() {
            PriceState::Set {
                per_gb_month: 0.023,
                currency: "USD".into(),
            }
        } else {
            PriceState::Unset
        };
        MyStorageView {
            size,
            copies: CopiesSource::Assumed,
            price,
            schemas: vec![SchemaRow {
                schema: "note".into(),
                rows: Some(3),
                bytes,
                index_bytes: None,
                avg_row_bytes: bytes.map(|b| b / 3),
                how: MeasureHow::Estimated,
                share: None,
                cost,
            }],
            totals: StorageTotals {
                rows: Some(3),
                bytes,
                index_bytes: None,
                cost,
            },
        }
    }

    fn measured() -> SizeState {
        SizeState::Measured {
            ds: "2026-11-30".into(),
            measured_at: Utc.with_ymd_and_hms(2026, 11, 30, 3, 20, 0).unwrap(),
        }
    }

    #[test]
    fn bytes_use_decimal_units() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(840), "840 B");
        assert_eq!(format_bytes(3_700), "3.7 KB");
        assert_eq!(format_bytes(4_000), "4 KB");
        assert_eq!(format_bytes(84_000), "84 KB");
        assert_eq!(format_bytes(1_200_000), "1.2 MB");
        assert_eq!(format_bytes(-5), "0 B");
    }

    #[test]
    fn cost_below_a_cent_reads_under() {
        assert_eq!(format_cost(0.000_002, "USD"), "under $0.01");
        assert_eq!(format_cost(0.0, "USD"), "under $0.01");
        assert_eq!(format_cost(0.426, "USD"), "$0.43");
        assert_eq!(format_cost(2.0, "CAD"), "CAD 2.00");
    }

    #[test]
    fn next_run_is_the_coming_3_20() {
        let before = Utc.with_ymd_and_hms(2026, 11, 30, 1, 0, 0).unwrap();
        let after = Utc.with_ymd_and_hms(2026, 11, 30, 3, 20, 0).unwrap();
        assert_eq!(
            next_run_after(before),
            Utc.with_ymd_and_hms(2026, 11, 30, 3, 20, 0).unwrap()
        );
        assert_eq!(
            next_run_after(after),
            Utc.with_ymd_and_hms(2026, 12, 1, 3, 20, 0).unwrap()
        );
    }

    #[test]
    fn dashboard_sentence_covers_each_state() {
        assert_eq!(
            dashboard_sentence(&view(measured(), Some(84_000), Some(0.000_002))),
            "About 84 KB, which costs the site under $0.01 a month."
        );
        assert_eq!(
            dashboard_sentence(&view(measured(), Some(84_000), None)),
            "About 84 KB."
        );
        assert_eq!(
            dashboard_sentence(&view(SizeState::NotMeasured, None, None)),
            "Your 3 records are counted, but their size isn't known yet."
        );
    }

    #[test]
    fn labels_for_average_and_copies() {
        let v = view(measured(), Some(11_100), None);
        assert_eq!(avg_label(&v.schemas[0]), "3.7 KB a record on average");
        assert_eq!(copies_label(CopiesSource::Reported(3)), "3 copies");
        assert_eq!(copies_label(CopiesSource::Set(1)), "1 copy");
        assert_eq!(copies_label(CopiesSource::Assumed), "1 copy assumed");
    }
}
