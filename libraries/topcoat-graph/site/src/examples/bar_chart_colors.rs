use crate::components::{
    bar_chart::bar_chart,
    chart::{ChartSeries, labels},
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        bar_chart(
            label: "Orders and returns by month",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![
                ChartSeries::new("Orders", [42., 58., 51., 73., 55., 68.]).color(
                    "#0d9488",
                ),
                ChartSeries::new("Returns", [18., 25., 21., 34., 20., 26.]).color(
                    "#6366f1",
                ),
            ],
            legend: true
        )
    })
}
