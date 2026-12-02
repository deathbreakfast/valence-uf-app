//! The Storage cost settings dialog: copies kept and the price per GB each month.
//!
//! Opened from How this is worked out and from the Cost may be higher / Size only banners.
//! Saving goes through [`save_storage_settings`], which checks `ValenceAdmin` and the ranges
//! again; the page refetches after a save.

use ::orbital::components::*;
use ::orbital::primitives::*;
use leptos::prelude::*;
use valence_backend::storage::{CopiesSource, StorageSettings, COPIES_MAX, COPIES_MIN};

use crate::server::{get_storage_settings, save_storage_settings};

use super::{arithmetic, plural};

const MODE_REPORT: &str = "report";
const MODE_SET: &str = "set";

/// What the form holds, parsed and checked.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ParsedSettings {
    pub copies_override: Option<i32>,
    pub price_per_gb_month: Option<f64>,
}

/// Parses the form. `copies` is read only when `set_copies` is true; an empty price means
/// "no price".
pub(crate) fn parse_settings(
    set_copies: bool,
    copies: &str,
    price: &str,
) -> Result<ParsedSettings, String> {
    let copies_override = if set_copies {
        match copies.trim().parse::<i32>() {
            Ok(n) if (COPIES_MIN..=COPIES_MAX).contains(&n) => Some(n),
            _ => {
                return Err(format!(
                    "Copies kept must be a whole number from {COPIES_MIN} to {COPIES_MAX}."
                ))
            }
        }
    } else {
        None
    };
    let price = price.trim().trim_start_matches('$').trim();
    let price_per_gb_month = if price.is_empty() {
        None
    } else {
        match price.parse::<f64>() {
            Ok(p) if p.is_finite() && p >= 0.0 => Some(p),
            _ => return Err("Price per GB each month must be a number, 0 or more.".to_string()),
        }
    };
    Ok(ParsedSettings {
        copies_override,
        price_per_gb_month,
    })
}

/// The label for "use what the database reports".
fn reported_label(copies: CopiesSource) -> String {
    match copies {
        CopiesSource::Reported(n) => format!(
            "Use the replicas the database reports ({n} {})",
            plural(n, "copy", "copies")
        ),
        CopiesSource::Assumed => {
            "Use the replicas the database reports (it can't see any)".to_string()
        }
        CopiesSource::Set(_) => "Use the replicas the database reports".to_string(),
    }
}

/// The server's message without the transport wrapper and the `validation:` prefix.
fn friendly_error(e: &ServerFnError) -> String {
    let text = e.to_string();
    text.rsplit_once("validation: ")
        .map_or(text.clone(), |(_, msg)| msg.to_string())
}

#[component]
pub(crate) fn StorageSettingsDialog(
    open: RwSignal<bool>,
    /// Database bytes for the preview, when measured.
    total_bytes: Option<i64>,
    /// Where the page's copy count comes from now.
    copies: CopiesSource,
    on_saved: Callback<()>,
) -> impl IntoView {
    view! {
        <Dialog open=open>
            <DialogSurface>
                <DialogBody>
                    <DialogTitle>"Storage cost settings"</DialogTitle>
                    <Show when=move || open.get()>
                        <SettingsLoader open=open total_bytes=total_bytes copies=copies on_saved=on_saved />
                    </Show>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    }
}

#[component]
fn SettingsLoader(
    open: RwSignal<bool>,
    total_bytes: Option<i64>,
    copies: CopiesSource,
    on_saved: Callback<()>,
) -> impl IntoView {
    let settings = Resource::new(|| (), |_| get_storage_settings());
    view! {
        <Suspense fallback=|| view! {
            <DialogContent>
                <Skeleton><SkeletonItem /><SkeletonItem /></Skeleton>
            </DialogContent>
        }>
            {move || settings.get().map(|res| match res {
                Ok(current) => view! {
                    <SettingsForm current=current open=open total_bytes=total_bytes copies=copies on_saved=on_saved />
                }.into_any(),
                Err(e) => view! {
                    <DialogContent>
                        <div data-testid="storage-settings-load-error">
                            <MessageBar intent=MessageBarIntent::Error>{e.to_string()}</MessageBar>
                        </div>
                    </DialogContent>
                }.into_any(),
            })}
        </Suspense>
    }
}

#[component]
fn SettingsForm(
    current: StorageSettings,
    open: RwSignal<bool>,
    total_bytes: Option<i64>,
    copies: CopiesSource,
    on_saved: Callback<()>,
) -> impl IntoView {
    let mode = RwSignal::new(Some(
        if current.copies_override.is_some() {
            MODE_SET
        } else {
            MODE_REPORT
        }
        .to_string(),
    ));
    let copies_text = RwSignal::new(
        current
            .copies_override
            .map(i64::from)
            .or(match copies {
                CopiesSource::Reported(n) => Some(n),
                _ => None,
            })
            .unwrap_or(1)
            .to_string(),
    );
    let price_text = RwSignal::new(
        current
            .price_per_gb_month
            .map(|p| p.to_string())
            .unwrap_or_default(),
    );
    let currency = StoredValue::new(current.currency.clone());
    let error = RwSignal::new(None::<String>);
    let saving = RwSignal::new(false);
    let set_copies = move || mode.get().as_deref() == Some(MODE_SET);
    // Copies the database reports, when it does (an override hides the reported count).
    let reported = match copies {
        CopiesSource::Reported(n) => n,
        _ => 1,
    };

    let preview = move || {
        let parsed = parse_settings(set_copies(), &copies_text.get(), &price_text.get()).ok()?;
        let n = parsed.copies_override.map_or(reported, i64::from);
        let price = parsed.price_per_gb_month;
        Some(currency.with_value(|c| {
            format!(
                "Preview: {}",
                arithmetic(total_bytes, n, price.map(|p| (p, c.as_str())))
            )
        }))
    };

    let save = Callback::new(move |_| {
        let parsed = match parse_settings(set_copies(), &copies_text.get(), &price_text.get()) {
            Ok(p) => p,
            Err(msg) => {
                error.set(Some(msg));
                return;
            }
        };
        error.set(None);
        saving.set(true);
        leptos::task::spawn_local_scoped(async move {
            let result =
                save_storage_settings(parsed.copies_override, parsed.price_per_gb_month).await;
            saving.set(false);
            match result {
                Ok(_) => {
                    open.set(false);
                    on_saved.run(());
                }
                Err(e) => error.set(Some(friendly_error(&e))),
            }
        });
    });

    view! {
        <DialogContent>
            <div data-testid="storage-settings-form">
                <Flex vertical=true gap=FlexGap::Large>
                    <Field label="Copies kept">
                        <Flex vertical=true gap=FlexGap::Small>
                            <div data-testid="storage-settings-copies-mode">
                                <RadioGroup bind=mode>
                                    <Radio value=MODE_REPORT label=reported_label(copies) />
                                    <Radio value=MODE_SET label="Set it myself" />
                                </RadioGroup>
                            </div>
                            <Show when=set_copies>
                                <div data-testid="storage-settings-copies">
                                    <Input bind=copies_text appearance=InputType::Number />
                                </div>
                            </Show>
                            <FormHint>"Count every full copy of the database: the primary, each replica, and a standby."</FormHint>
                        </Flex>
                    </Field>
                    <Field label="Price per GB each month">
                        <Flex vertical=true gap=FlexGap::Small>
                            <div data-testid="storage-settings-price">
                                <Input bind=price_text appearance=InputAppearance::with_placeholder("0.115") />
                            </div>
                            <FormHint>"Your database disk's price, which is often higher than file storage. Leave it empty to show sizes only. Meson has its own setting."</FormHint>
                        </Flex>
                    </Field>
                    <div data-testid="storage-settings-preview">
                        <Body1>{preview}</Body1>
                    </div>
                    {move || error.get().map(|e| view! {
                        <div data-testid="storage-settings-error">
                            <MessageBar intent=MessageBarIntent::Error>{e}</MessageBar>
                        </div>
                    })}
                </Flex>
            </div>
        </DialogContent>
        <DialogActions>
            <div data-testid="storage-settings-cancel">
                <Button appearance=ButtonAppearance::Secondary on_click=Callback::new(move |_| open.set(false))>
                    "Cancel"
                </Button>
            </div>
            <div data-testid="storage-settings-save">
                <Button
                    appearance=ButtonAppearance::Primary
                    loading=Signal::from(saving)
                    disabled=Signal::from(saving)
                    on_click=save
                >
                    "Save"
                </Button>
            </div>
        </DialogActions>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_mode_ignores_the_copies_box() {
        assert_eq!(
            parse_settings(false, "junk", "0.115"),
            Ok(ParsedSettings {
                copies_override: None,
                price_per_gb_month: Some(0.115),
            })
        );
    }

    #[test]
    fn set_mode_checks_the_range() {
        assert_eq!(
            parse_settings(true, " 2 ", "").map(|p| p.copies_override),
            Ok(Some(2))
        );
        assert!(parse_settings(true, "0", "").is_err());
        assert!(parse_settings(true, "11", "").is_err());
        assert!(parse_settings(true, "2.5", "").is_err());
    }

    #[test]
    fn price_is_optional_and_not_negative() {
        assert_eq!(
            parse_settings(false, "", "  ").map(|p| p.price_per_gb_month),
            Ok(None)
        );
        assert_eq!(
            parse_settings(false, "", "$0.10").map(|p| p.price_per_gb_month),
            Ok(Some(0.1))
        );
        assert!(parse_settings(false, "", "-1").is_err());
        assert!(parse_settings(false, "", "NaN").is_err());
        assert!(parse_settings(false, "", "abc").is_err());
    }

    #[test]
    fn reported_label_says_when_it_cannot_see_replicas() {
        assert_eq!(
            reported_label(CopiesSource::Reported(2)),
            "Use the replicas the database reports (2 copies)"
        );
        assert!(reported_label(CopiesSource::Assumed).ends_with("(it can't see any)"));
    }

    #[test]
    fn friendly_error_drops_the_prefix() {
        let e = ServerFnError::new("validation: Copies kept must be 1 to 10, not 0");
        assert_eq!(friendly_error(&e), "Copies kept must be 1 to 10, not 0");
    }
}
