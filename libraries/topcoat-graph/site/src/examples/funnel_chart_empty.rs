use crate::components::funnel_chart::funnel_chart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { funnel_chart(label: "Trial conversion", items: vec![]) })
}
