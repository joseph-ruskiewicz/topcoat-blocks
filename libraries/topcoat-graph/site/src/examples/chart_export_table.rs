use crate::components::{
    chart::{ChartSeries, labels},
    chart_export::chart_export,
    line_chart::line_chart,
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            chart_export(
                filename: "orders",
                svg: false,
                png: false,
                line_chart(
                    label: "Orders",
                    category_header: "Month",
                    categories: labels(
                        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"],
                    ),
                    series: vec![
                        ChartSeries::new(
                            "Orders",
                            [31., 48., 45., 68., 41., 60., 39., 63.],
                        ),
                    ],
                    height: 220
                )
            )
        },
    )
}
