use crate::components::waterfall_chart::waterfall_chart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { waterfall_chart(label: "Monthly cash flow", steps: vec![]) })
}
