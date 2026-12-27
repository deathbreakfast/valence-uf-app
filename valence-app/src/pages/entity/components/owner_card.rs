use leptos::prelude::*;
use orbital::components::{Card, CardContent, Link};
use orbital::primitives::*;

use crate::components::{ValenceHelpCardHeader, ValenceOwnerIdentity, ValenceOwnerTransferHistory};
use crate::server::Owner;

#[component]
pub fn EntityOwnerCard(owner: Owner) -> impl IntoView {
    let transfers = owner.transfers.clone();
    let owner_path = owner.owner_entity_path.clone();
    let open_items = RwSignal::new(std::collections::HashSet::<String>::new());

    view! {
        <div id="valence-entity-owner" data-testid="valence-entity-owner-card">
            <Card>
                <ValenceHelpCardHeader title="Owner" description="Who this record belongs to." />
                <CardContent>
                    <Flex vertical=true gap=FlexGap::Medium>
                        <ValenceOwnerIdentity owner=owner />
                        <div data-testid="valence-owner-transfers">
                            <Accordion open_items=open_items collapsible=true>
                                <AccordionItem value="transfers">
                                    <AccordionHeader slot>"Transfer history"</AccordionHeader>
                                    <ValenceOwnerTransferHistory transfers=transfers />
                                </AccordionItem>
                            </Accordion>
                        </div>
                        {owner_path.map(|path| view! {
                            <span data-testid="valence-owner-entity-link">
                                <Link href=path>"Open owner record"</Link>
                            </span>
                        })}
                    </Flex>
                </CardContent>
            </Card>
        </div>
    }
}
