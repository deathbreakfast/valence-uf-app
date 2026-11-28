use leptos::prelude::*;
use orbital::components::{Stack, StackConfig, Title3};
use orbital::primitives::*;

/// Who can open this page and what it shows them.
pub const WHO_CAN_SEE: &str = "Everyone signed in can open schema pages. Record ids show; stored values show only on records your read policy allows.";

/// Breadcrumb Schemas › name, the schema name, and who can see what on this page.
#[component]
pub fn SchemaTopBar(schema_name: String) -> impl IntoView {
    let crumb = schema_name.clone();

    view! {
        <div id="valence-schema-top-bar" data-testid="valence-schema-top-bar">
            <Stack config=StackConfig::vertical(FlexGap::Size(8))>
                <div data-testid="valence-schema-breadcrumb">
                    <Breadcrumb>
                        <BreadcrumbItem>
                            <BreadcrumbButton href=crate::paths::SCHEMA.to_string()>"Schemas"</BreadcrumbButton>
                        </BreadcrumbItem>
                        <BreadcrumbDivider />
                        <BreadcrumbItem>
                            <BreadcrumbButton current=true>{crumb}</BreadcrumbButton>
                        </BreadcrumbItem>
                    </Breadcrumb>
                </div>
                <Flex align=FlexAlign::Center gap=FlexGap::Small>
                    <Title3>{schema_name}</Title3>
                    <Badge>"Table"</Badge>
                </Flex>
                <div data-testid="valence-schema-who-can-see">
                    <MessageBar intent=MessageBarIntent::Info>
                        <MessageBarBody>{WHO_CAN_SEE}</MessageBarBody>
                    </MessageBar>
                </div>
            </Stack>
        </div>
    }
}
