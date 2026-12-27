use crate::components::{
    chart::{ChartFormat, ChartSeries, labels},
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
            label: "Revenue by month",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![ChartSeries::new("Revenue", [42., 58., 51., 73., 55., 68.])],
            crosshair: true,
            value_format: ChartFormat::Currency("USD")
        )
    })
}
