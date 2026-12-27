use crate::components::treemap::treemap;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { treemap(label: "Sessions by channel", nodes: vec![]) })
}
