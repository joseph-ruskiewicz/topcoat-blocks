use crate::components::activity_feed::activity_feed;
use crate::components::topcoat_activity::{Action, Feed};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = {
        let mut f = Feed::default();
        f.record("a", "Sam", Action::Created, "Proposal", 1797240000000);
        f.record("b", "Jo", Action::Commented, "Proposal", 1797240100000);
        f
    };
    Ok(view! { activity_feed(data: data, title: "Document review") })
}
