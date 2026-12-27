use crate::components::{
    bar_chart::bar_chart,
    chart::{ChartFormat, ChartSeries, labels},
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
            label: "Revenue by month",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![ChartSeries::new("Revenue", [42., 58., 51., 73., 55., 68.])],
            value_format: ChartFormat::Currency("USD")
        )
    })
}
