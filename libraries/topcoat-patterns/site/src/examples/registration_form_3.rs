use crate::components::registration_form::registration_form;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { registration_form(title: "Create a workspace", organization: true) })
}
