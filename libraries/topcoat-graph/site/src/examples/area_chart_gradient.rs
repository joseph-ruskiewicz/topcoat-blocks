use crate::components::{
    area_chart::area_chart,
    chart::{ChartSeries, labels},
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
        area_chart(
            label: "Monthly orders",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![ChartSeries::new("Orders", [42., 58., 51., 73., 55., 68.])],
            gradient: true,
            curve: Curve::Smooth
        )
    })
}
