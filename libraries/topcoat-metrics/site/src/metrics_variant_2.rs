use crate::components::metric_strip::metric_strip;
use crate::components::topcoat_metrics::{Metric, Metrics};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Metrics(vec![
        Metric::new("Uptime", vec![97, 98, 99], 99),
        Metric::new("Success rate", vec![91, 96, 94], 95),
    ]);
    Ok(view! { metric_strip(data: data, title: "Service quality") })
}
