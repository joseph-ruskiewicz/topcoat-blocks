use crate::components::{
    chart::ChartFormat,
    scatter_chart::scatter_chart,
    scatter_chart::{Point, ScatterSeries},
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        scatter_chart(
            label: "Ad spend and orders",
            x_label: "Spend",
            y_label: "Orders",
            x_format: ChartFormat::Currency("USD"),
            series: vec![
                ScatterSeries::new(
                    "Search",
                    vec![
                        Point::new(12., 32.).size(28.).name("A"),
                        Point::new(18., 52.).size(50.).name("B"),
                        Point::new(25., 46.).size(39.).name("C"),
                        Point::new(31., 65.).size(20.).name("D"),
                        Point::new(38., 60.).size(32.).name("E"),
                        Point::new(43., 85.).size(90.).name("F"),
                    ],
                ),
            ],
            bubbles: true,
            show_labels: true,
            size_label: "Visitors",
            grid: false
        )
    })
}
