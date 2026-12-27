use crate::components::{
    bar_chart::bar_chart,
    chart::{ChartSeries, labels},
    chart_reference::Reference,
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
            label: "Monthly orders",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![ChartSeries::new("Orders", [42., 58., 51., 73., 55., 68.])],
            references: vec![Reference::Line(60., "Goal".into())]
        )
    })
}
