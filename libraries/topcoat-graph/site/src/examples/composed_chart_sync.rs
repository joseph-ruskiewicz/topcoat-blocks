use crate::components::{
    chart::{ChartSeries, labels},
    chart_controls::chart_controls,
    composed_chart::Mark,
    composed_chart::composed_chart,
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
            chart_controls(
                sync: true,
                composed_chart(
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
                        ChartSeries::new(
                            "Shipped",
                            [28., 42., 38., 56., 37., 54., 32., 49.],
                        ),
                    ],
                    marks: vec![Mark::Bar, Mark::Line],
                    height: 150
                )
                line_chart(
                    label: "Returns",
                    category_header: "Month",
                    categories: labels(
                        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"],
                    ),
                    series: vec![
                        ChartSeries::new("Returns", [3., 7., 4., 6., 5., 9., 4., 2.]),
                    ],
                    height: 150
                )
            )
        },
    )
}
