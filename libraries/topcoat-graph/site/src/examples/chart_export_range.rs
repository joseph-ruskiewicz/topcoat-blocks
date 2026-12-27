use crate::components::{
    bar_chart::bar_chart,
    chart::{ChartSeries, labels},
    chart_controls::chart_controls,
    chart_export::chart_export,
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
                chart_controls(
                    window: 5,
                    bar_chart(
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
            )
        },
    )
}
