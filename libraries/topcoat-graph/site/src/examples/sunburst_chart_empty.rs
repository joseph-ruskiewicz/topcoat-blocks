use crate::components::sunburst_chart::sunburst_chart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { sunburst_chart(label: "Sessions by channel", nodes: vec![]) })
}
