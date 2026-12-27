use crate::components::box_plot::box_plot;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { box_plot(label: "Delivery times in minutes", groups: vec![]) })
}
