use crate::components::auth_panel::auth_panel;
use crate::components::topcoat_auth::Providers;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Providers::new(&["GitHub", "GitLab"]).demo();
    Ok(view! { auth_panel(data: data, title: "Developer login") })
}
