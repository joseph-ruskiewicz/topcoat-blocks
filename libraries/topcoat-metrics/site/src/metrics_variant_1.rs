use crate::components::metric_strip::metric_strip;
use crate::components::topcoat_metrics::{Metric, Metrics};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Metrics(vec![Metric::new("Orders", vec![23, 35, 54], 50)]);
    Ok(view! { metric_strip(data: data, title: "Order volume") })
}
