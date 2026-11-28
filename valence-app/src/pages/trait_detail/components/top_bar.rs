use leptos::prelude::*;
use orbital::components::{Stack, StackConfig, Title3};
use orbital::primitives::*;

/// Breadcrumb Traits › name and the trait name.
#[component]
pub fn TraitTopBar(trait_name: String) -> impl IntoView {
    let crumb = trait_name.clone();

    view! {
        <div id="valence-trait-top-bar" data-testid="valence-trait-top-bar" style="margin-bottom: 24px;">
            <Stack config=StackConfig::vertical(FlexGap::Size(8))>
                <div data-testid="valence-trait-breadcrumb">
                    <Breadcrumb>
                        <BreadcrumbItem>
                            <BreadcrumbButton href=crate::paths::TRAITS.to_string()>"Traits"</BreadcrumbButton>
                        </BreadcrumbItem>
                        <BreadcrumbDivider />
                        <BreadcrumbItem>
                            <BreadcrumbButton current=true>{crumb}</BreadcrumbButton>
                        </BreadcrumbItem>
                    </Breadcrumb>
                </div>
                <Flex align=FlexAlign::Center gap=FlexGap::Small>
                    <Title3>{trait_name}</Title3>
                    <Badge>"Trait"</Badge>
                </Flex>
            </Stack>
        </div>
    }
}
