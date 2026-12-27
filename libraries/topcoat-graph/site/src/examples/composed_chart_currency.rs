use crate::components::{
    chart::ChartFormat,
    chart::{ChartSeries, labels},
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
            label: "Revenue and costs by month",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![
                ChartSeries::new("Revenue", [52., 64., 42., 70., 63., 77.]),
                ChartSeries::new("Costs", [45., 49., 52., 53., 58., 63.]),
            ],
            marks: vec![Mark::Bar, Mark::Line],
            value_format: ChartFormat::Currency("USD"),
            legend: true
        )
    })
}
