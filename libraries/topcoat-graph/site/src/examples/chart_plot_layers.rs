use crate::components::{
    chart::{ChartSeries, labels},
    chart_plot::{Mark, chart_plot},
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
        chart_plot(
            label: "Orders and returns by month",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![
                ChartSeries::new("Orders", [42., 58., 51., 73., 55., 68.]),
                ChartSeries::new("Returns", [18., 25., 21., 34., 20., 26.]),
            ],
            marks: vec![Mark::Area, Mark::Line],
            legend: true,
            gradient: true,
            curve: Curve::Smooth
        )
    })
}
