use crate::components::order_checkout::order_checkout;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            order_checkout(
                item: "Canvas tote",
                price: 2800,
                delivery: &[("Standard", 400), ("Express", 950)]
            )
        },
    )
}
