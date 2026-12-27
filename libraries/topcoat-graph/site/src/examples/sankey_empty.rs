use crate::components::sankey::sankey;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { sankey(label: "Visitors by acquisition channel", links: vec![]) })
}
