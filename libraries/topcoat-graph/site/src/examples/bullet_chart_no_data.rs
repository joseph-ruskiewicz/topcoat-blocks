use crate::components::bullet_chart::bullet_chart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { bullet_chart(label: "Quarterly completion", items: vec![]) })
}
