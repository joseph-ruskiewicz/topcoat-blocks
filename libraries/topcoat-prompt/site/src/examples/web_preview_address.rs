use crate::components::web_preview::web_preview;
use topcoat::{Result, context::Cx, view::{View, component, view}};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { web_preview(title: "Unsecured address", url: "http://example.org") })
}
