use crate::components::{
    area_chart::area_chart,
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
        area_chart(
            label: "Orders and returns by month",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![
                ChartSeries::new("Orders", [42., 58., 51., 73., 55., 68.]),
                ChartSeries::new("Returns", [18., 25., 21., 34., 20., 26.]),
            ],
            interactive_legend: true,
            crosshair: true
        )
    })
}
