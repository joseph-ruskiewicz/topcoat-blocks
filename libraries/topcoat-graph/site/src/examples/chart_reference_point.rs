use crate::components::{
    chart::{ChartSeries, labels},
    chart_reference::Reference,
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
            references: vec![Reference::Dot(3, 73., "Launch".into())],
            include_zero: true
        )
    })
}
