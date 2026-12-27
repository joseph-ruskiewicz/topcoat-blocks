use crate::components::{chart::labels, radar_chart::radar_chart};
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
            series: vec![]
        )
    })
}
