use crate::components::{
    chart::{ChartSeries, labels},
    chart_reference::Reference,
    composed_chart::Mark,
    composed_chart::composed_chart,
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
            label: "Target and average by month",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![
                ChartSeries::new("Orders", [52., 64., 42., 70., 63., 77.]),
                ChartSeries::new("Average", [45., 49., 52., 53., 58., 63.]),
            ],
            marks: vec![Mark::Bar, Mark::Line],
            references: vec![Reference::Line(65., "Goal".into())],
            crosshair: true
        )
    })
}
