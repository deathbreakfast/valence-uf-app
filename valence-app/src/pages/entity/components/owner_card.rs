use leptos::prelude::*;
use orbital::components::{Caption1, Card, CardContent, Stack, StackConfig};
use orbital::primitives::*;

use crate::components::{ValenceHelpCardHeader, ValenceOwnerIdentity, ValenceOwnerTransferHistory};
use crate::server::Owner;

#[component]
pub fn EntityOwnerCard(owner: Owner) -> impl IntoView {
    let transfers = owner.transfers.clone();

    view! {
        <div id="valence-entity-owner" data-testid="valence-entity-owner-card" style="width: 100%;">
            <Card>
                <ValenceHelpCardHeader
                    title="Owner"
                    description="Who this record belongs to."
                    info=view! {
                        <Caption1>
                            "The name shows when your read policy lets you read the owner's user record. The email shows only when that policy allows it."
                        </Caption1>
                    }.into_any()
                />
                <CardContent>
                    <Stack config=StackConfig::vertical(FlexGap::Size(16))>
                        <ValenceOwnerIdentity owner=owner />
                        <div data-testid="valence-owner-transfers">
                            <Accordion collapsible=true>
                                <AccordionItem value="transfers">
                                    <AccordionHeader slot>"Transfer history"</AccordionHeader>
                                    <ValenceOwnerTransferHistory transfers=transfers />
                                </AccordionItem>
                            </Accordion>
                        </div>
                    </Stack>
                </CardContent>
            </Card>
        </div>
    }
}
