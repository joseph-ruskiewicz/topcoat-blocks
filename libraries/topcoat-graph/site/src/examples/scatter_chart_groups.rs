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
                        Point::new(12., 32.),
                        Point::new(18., 52.),
                        Point::new(25., 46.),
                        Point::new(31., 65.),
                        Point::new(38., 60.),
                        Point::new(43., 85.),
                    ],
                ),
                ScatterSeries::new(
                    "Social",
                    vec![
                        Point::new(15., 40.),
                        Point::new(23., 28.),
                        Point::new(33., 50.),
                        Point::new(42., 69.),
                    ],
                ),
            ],
            interactive_legend: true
        )
    })
}
