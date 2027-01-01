use crate::components::onboarding_checklist::onboarding_checklist;
use crate::components::topcoat_onboarding::Checklist;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = {
        let mut list = Checklist::new(&["Choose a domain", "Publish a page"]);
        list.complete(0);
        list
    };
    Ok(view! { onboarding_checklist(data: data, title: "Publish a site") })
}
