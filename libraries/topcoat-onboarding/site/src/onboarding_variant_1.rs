use crate::components::onboarding_checklist::onboarding_checklist;
use crate::components::topcoat_onboarding::Checklist;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Checklist::new(&["Name your team", "Send invitations", "Assign roles"]);
    Ok(view! { onboarding_checklist(data: data, title: "Invite a team") })
}
