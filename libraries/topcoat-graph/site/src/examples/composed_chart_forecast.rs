use crate::components::{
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
            label: "Forecast and actual by month",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![
                ChartSeries::new("Forecast", [52., 64., 42., 70., 63., 77.]),
                ChartSeries::new("Actual", [41., 58., 53., 60., 72., 75.]),
            ],
            marks: vec![Mark::Area, Mark::Line],
            gradient: true,
            legend: true,
            dashed: true
        )
    })
}
