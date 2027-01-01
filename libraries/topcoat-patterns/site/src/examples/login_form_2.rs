use crate::components::login_form::login_form;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { login_form(title: "Open your workspace", remember: true) })
}
