//! The Storage page's fallback banners.
//!
//! [`banners`] picks them from the page state and is pure, so every fallback is unit-tested;
//! [`StorageBanners`] draws them. "History isn't available right now" is drawn inside the
//! Last 30 days card instead, where the missing chart is.

use ::orbital::components::*;
use ::orbital::primitives::*;
use leptos::prelude::*;
use valence_backend::storage::{CopiesSource, MeasureHow, PriceState, SiteStorage, SizeState};

use super::{age_days, plural};

/// One banner above the stats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Banner {
    /// No run yet: rows are live and sizes blank.
    NotMeasured,
    /// Spectra couldn't be read for the sizes.
    SizesUnavailable,
    /// The newest run is older than the stale threshold.
    Stale {
        /// Whole days since that run.
        days: i64,
    },
    /// The backend can't report bytes per table, so sizes are sampled.
    Estimated,
    /// Schemas whose measurement failed in the newest run.
    Failed(Vec<String>),
    /// No replicas reported and none set: cost counts one copy.
    CopiesAssumed,
    /// No price set: sizes only.
    SizeOnly,
}

/// The banners for `site` at `now`, in the order they're drawn.
pub(crate) fn banners(site: &SiteStorage, now: chrono::DateTime<chrono::Utc>) -> Vec<Banner> {
    let v = &site.view;
    let mut out = Vec::new();
    let sized = match &v.size {
        SizeState::NotMeasured => {
            out.push(Banner::NotMeasured);
            false
        }
        SizeState::Unavailable => {
            out.push(Banner::SizesUnavailable);
            false
        }
        SizeState::Stale { measured_at, .. } => {
            out.push(Banner::Stale {
                days: age_days(*measured_at, now),
            });
            true
        }
        SizeState::Measured { .. } => true,
    };
    if !sized {
        return out;
    }
    if v.schemas.iter().any(|s| s.how == MeasureHow::Estimated) {
        out.push(Banner::Estimated);
    }
    if !v.failed_schemas.is_empty() {
        out.push(Banner::Failed(v.failed_schemas.clone()));
    }
    if v.copies == CopiesSource::Assumed {
        out.push(Banner::CopiesAssumed);
    }
    if v.price == PriceState::Unset {
        out.push(Banner::SizeOnly);
    }
    out
}

/// "account_membership and user_counter", "a, b and c".
fn join_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[component]
pub(crate) fn StorageBanners(
    site: SiteStorage,
    chronon_url: Option<String>,
    open_settings: Callback<()>,
) -> impl IntoView {
    let has_chronon = chronon_url.is_some();
    banners(&site, chrono::Utc::now())
        .into_iter()
        .map(|banner| {
            let chronon_url = chronon_url.clone();
            match banner {
                Banner::NotMeasured => {
                    let body = if has_chronon {
                        "Valence hasn't run its daily storage measurement, so rows are counted live and sizes are blank. The first run is at 3:20 AM."
                    } else {
                        "Valence hasn't run its daily storage measurement, so sizes are blank. Chronon isn't running on this host, so no run is scheduled."
                    };
                    view! {
                        <div data-testid="storage-banner-not-measured">
                            <MessageBar intent=MessageBarIntent::Info>
                                <MessageBarBody>
                                    <MessageBarTitle>"Not measured yet"</MessageBarTitle>
                                    {body}
                                </MessageBarBody>
                            </MessageBar>
                        </div>
                    }
                    .into_any()
                }
                Banner::SizesUnavailable => view! {
                    <div data-testid="storage-banner-unavailable">
                        <MessageBar intent=MessageBarIntent::Warning>
                            <MessageBarBody>
                                <MessageBarTitle>"Sizes aren't available right now"</MessageBarTitle>
                                "Spectra didn't answer, so sizes are blank. They come back when Spectra does."
                            </MessageBarBody>
                        </MessageBar>
                    </div>
                }
                .into_any(),
                Banner::Stale { days } => {
                    let title = format!("These sizes are {days} {} old", plural(days, "day", "days"));
                    let action = chronon_url.map(|url| {
                        view! {
                            <MessageBarActions>
                                <Link href=url>"Open the run in Chronon"</Link>
                            </MessageBarActions>
                        }
                    });
                    view! {
                        <div data-testid="storage-banner-stale">
                            <MessageBar intent=MessageBarIntent::Warning>
                                <MessageBarBody>
                                    <MessageBarTitle>{title}</MessageBarTitle>
                                    "The daily run hasn't measured since then. Rows, sizes and cost are from the last good run."
                                </MessageBarBody>
                                {action}
                            </MessageBar>
                        </div>
                    }
                    .into_any()
                }
                Banner::Estimated => view! {
                    <div data-testid="storage-banner-estimated">
                        <MessageBar intent=MessageBarIntent::Info>
                            <MessageBarBody>
                                <MessageBarTitle>"Estimated sizes"</MessageBarTitle>
                                "This database can't report a size per table, so each schema is worked out from a sample of rows."
                            </MessageBarBody>
                        </MessageBar>
                    </div>
                }
                .into_any(),
                Banner::Failed(names) => {
                    let n = i64::try_from(names.len()).unwrap_or(i64::MAX);
                    let title = format!(
                        "{n} {} {} measured",
                        plural(n, "schema", "schemas"),
                        plural(n, "wasn't", "weren't")
                    );
                    let body = format!(
                        "{} couldn't be measured during the run. The total leaves {} out; the next run tries again.",
                        join_names(&names),
                        plural(n, "it", "them")
                    );
                    view! {
                        <div data-testid="storage-banner-failed">
                            <MessageBar intent=MessageBarIntent::Warning>
                                <MessageBarBody>
                                    <MessageBarTitle>{title}</MessageBarTitle>
                                    {body}
                                </MessageBarBody>
                            </MessageBar>
                        </div>
                    }
                    .into_any()
                }
                Banner::CopiesAssumed => view! {
                    <div data-testid="storage-banner-copies">
                        <MessageBar intent=MessageBarIntent::Info>
                            <MessageBarBody>
                                <MessageBarTitle>"Cost may be higher"</MessageBarTitle>
                                "Valence can't see replicas from its connection, so this counts one copy."
                            </MessageBarBody>
                            <MessageBarActions>
                                <Button on_click=Callback::new(move |_| open_settings.run(()))>"Set copies kept"</Button>
                            </MessageBarActions>
                        </MessageBar>
                    </div>
                }
                .into_any(),
                Banner::SizeOnly => view! {
                    <div data-testid="storage-banner-size-only">
                        <MessageBar intent=MessageBarIntent::Info>
                            <MessageBarBody>
                                <MessageBarTitle>"Size only"</MessageBarTitle>
                                "No storage price is set, so there's no cost estimate."
                            </MessageBarBody>
                            <MessageBarActions>
                                <Button on_click=Callback::new(move |_| open_settings.run(()))>"Set a price"</Button>
                            </MessageBarActions>
                        </MessageBar>
                    </div>
                }
                .into_any(),
            }
        })
        .collect_view()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone, Utc};
    use valence_backend::storage::{HistoryState, SchemaRow, StorageTotals, ValenceStorageView};

    fn now() -> chrono::DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 24, 12, 0, 0).unwrap()
    }

    fn row(schema: &str, how: MeasureHow) -> SchemaRow {
        SchemaRow {
            schema: schema.into(),
            rows: Some(10),
            bytes: Some(1_000),
            index_bytes: Some(100),
            avg_row_bytes: Some(100),
            how,
            share: Some(0.5),
            cost: Some(0.01),
        }
    }

    fn site(size: SizeState) -> SiteStorage {
        SiteStorage {
            view: ValenceStorageView {
                size,
                copies: CopiesSource::Reported(2),
                price: PriceState::Set {
                    per_gb_month: 0.115,
                    currency: "USD".into(),
                },
                history: HistoryState::NoneYet,
                schemas: vec![row("todo", MeasureHow::Measured)],
                failed_schemas: Vec::new(),
                totals: StorageTotals::default(),
            },
            top_owners: Vec::new(),
            run_id: None,
            measured_at: None,
        }
    }

    fn measured() -> SizeState {
        SizeState::Measured {
            ds: "2026-11-24".into(),
            measured_at: now() - Duration::hours(8),
        }
    }

    #[test]
    fn healthy_run_has_no_banners() {
        assert!(banners(&site(measured()), now()).is_empty());
    }

    #[test]
    fn not_measured_shows_only_that_banner() {
        let mut s = site(SizeState::NotMeasured);
        s.view.price = PriceState::Unset;
        s.view.copies = CopiesSource::Assumed;
        assert_eq!(banners(&s, now()), vec![Banner::NotMeasured]);
        assert_eq!(
            banners(&site(SizeState::Unavailable), now()),
            vec![Banner::SizesUnavailable]
        );
    }

    #[test]
    fn stale_counts_whole_days() {
        let s = site(SizeState::Stale {
            ds: "2026-11-21".into(),
            measured_at: now() - Duration::days(3) - Duration::hours(2),
        });
        assert_eq!(banners(&s, now()), vec![Banner::Stale { days: 3 }]);
    }

    #[test]
    fn estimated_failed_copies_and_price_stack_in_order() {
        let mut s = site(measured());
        s.view.schemas = vec![
            row("todo", MeasureHow::Estimated),
            row("tag", MeasureHow::Failed),
        ];
        s.view.failed_schemas = vec!["tag".into(), "user_counter".into()];
        s.view.copies = CopiesSource::Assumed;
        s.view.price = PriceState::Unset;
        assert_eq!(
            banners(&s, now()),
            vec![
                Banner::Estimated,
                Banner::Failed(vec!["tag".into(), "user_counter".into()]),
                Banner::CopiesAssumed,
                Banner::SizeOnly,
            ]
        );
    }

    #[test]
    fn set_copies_never_warn() {
        let mut s = site(measured());
        s.view.copies = CopiesSource::Set(3);
        assert!(banners(&s, now()).is_empty());
    }

    #[test]
    fn names_join_like_a_sentence() {
        assert_eq!(join_names(&["a".into()]), "a");
        assert_eq!(join_names(&["a".into(), "b".into()]), "a and b");
        assert_eq!(
            join_names(&["a".into(), "b".into(), "c".into()]),
            "a, b and c"
        );
    }
}
