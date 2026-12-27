use crate::components::{
    chart::{ChartSeries, labels},
    composed_chart::Mark,
    composed_chart::composed_chart,
    topcoat_graph::Curve,
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        composed_chart(
            label: "Three layers by month",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![
                ChartSeries::new("Capacity", [75., 84., 64., 85., 78., 94.]),
                ChartSeries::new("Orders", [52., 64., 42., 70., 63., 77.]),
                ChartSeries::new("Target", [45., 49., 52., 53., 58., 63.]),
            ],
            marks: vec![Mark::Area, Mark::Bar, Mark::Line],
            interactive_legend: true,
            curve: Curve::Smooth,
            animated: true
        )
    })
}
