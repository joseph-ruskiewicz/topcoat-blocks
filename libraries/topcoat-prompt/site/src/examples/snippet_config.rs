use crate::components::snippet::snippet;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { snippet(text: "[server]\nport = 4000", label: "Copy settings") })
}
