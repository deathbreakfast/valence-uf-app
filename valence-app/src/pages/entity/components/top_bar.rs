use leptos::prelude::*;
use orbital::components::{Caption1, Stack, StackConfig, Title3};
use orbital::primitives::*;

/// Purpose title of the console's declared read for this page (see
/// `server::entities::get_entity_view`).
pub const SHOWN_UNDER_PURPOSE: &str = "Show a record on its detail page";

/// Breadcrumb Schemas › schema › record, the record's title with "schema · id"
/// under it, and (for a record the viewer can read) the declared use it's shown under.
#[component]
pub fn EntityTopBar(
    schema_name: String,
    record_id: String,
    /// Record title; the id when the record has none or can't be read.
    title: String,
    #[prop(optional)] show_purpose: bool,
) -> impl IntoView {
    let schema_href = valence_backend::valence_schema_path(&schema_name);
    let subtitle = format!("{schema_name} · {record_id}");
    let crumb = title.clone();

    view! {
        <div id="valence-entity-top-bar" data-testid="valence-entity-top-bar">
            <Stack config=StackConfig::vertical(FlexGap::Size(8))>
                <div data-testid="valence-entity-breadcrumb">
                    <Breadcrumb>
                        <BreadcrumbItem>
                            <BreadcrumbButton href=crate::paths::SCHEMA.to_string()>"Schemas"</BreadcrumbButton>
                        </BreadcrumbItem>
                        <BreadcrumbDivider />
                        <BreadcrumbItem>
                            <BreadcrumbButton href=schema_href>{schema_name}</BreadcrumbButton>
                        </BreadcrumbItem>
                        <BreadcrumbDivider />
                        <BreadcrumbItem>
                            <BreadcrumbButton current=true>{crumb}</BreadcrumbButton>
                        </BreadcrumbItem>
                    </Breadcrumb>
                </div>
                <div data-testid="valence-entity-title">
                    <Title3>{title}</Title3>
                </div>
                <Caption1>{subtitle}</Caption1>
                {show_purpose.then(|| view! {
                    <div data-testid="valence-entity-shown-under">
                        <MessageBar intent=MessageBarIntent::Info>
                            <MessageBarBody>
                                "Shown under the console's declared use "
                                <strong>{SHOWN_UNDER_PURPOSE}</strong>
                                ". You see the fields this record's read policy lets you read."
                            </MessageBarBody>
                        </MessageBar>
                    </div>
                })}
            </Stack>
        </div>
    }
}

/// The record's title field when it has one, else its id.
pub fn record_title(values: &std::collections::BTreeMap<String, String>, id: &str) -> String {
    ["title", "name", "display_name", "label"]
        .iter()
        .find_map(|key| values.get(*key).filter(|v| !v.trim().is_empty()).cloned())
        .unwrap_or_else(|| id.to_string())
}

#[cfg(test)]
mod tests {
    use super::record_title;
    use std::collections::BTreeMap;

    #[test]
    fn title_field_wins() {
        let values = BTreeMap::from([("title".to_string(), "Renew the certificate".to_string())]);
        assert_eq!(record_title(&values, "td_1"), "Renew the certificate");
    }

    #[test]
    fn blank_or_missing_title_falls_back_to_id_sad() {
        let values = BTreeMap::from([("title".to_string(), " ".to_string())]);
        assert_eq!(record_title(&values, "td_1"), "td_1");
        assert_eq!(record_title(&BTreeMap::new(), "td_1"), "td_1");
    }
}
