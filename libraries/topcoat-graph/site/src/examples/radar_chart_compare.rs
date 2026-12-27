use crate::components::{
    chart::{ChartSeries, labels},
    radar_chart::radar_chart,
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        radar_chart(
            label: "Store performance out of 100",
            categories: labels(
                ["Speed", "Quality", "Support", "Value", "Choice", "Delivery"],
            ),
            maximum: 100.,
            series: vec![
                ChartSeries::new("Store A", [86., 62., 90., 71., 84., 58.]),
                ChartSeries::new("Store B", [58., 87., 66., 91., 62., 78.]),
            ],
            interactive_legend: true
        )
    })
}
