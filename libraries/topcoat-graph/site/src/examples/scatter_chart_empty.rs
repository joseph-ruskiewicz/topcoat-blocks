use crate::components::{chart::ChartFormat, scatter_chart::scatter_chart};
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
            series: vec![]
        )
    })
}
