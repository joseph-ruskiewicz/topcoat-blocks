use crate::components::{
    chart::{ChartSeries, labels},
    line_chart::line_chart,
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        line_chart(
            label: "Monthly orders",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![ChartSeries::new("Orders", [42., 58., 51., 73., 55., 68.])],
            dashed_grid: true,
            label_every: 2
        )
    })
}
