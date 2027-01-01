use crate::components::order_checkout::order_checkout;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        order_checkout(
            item: "Studio mug",
            price: 1600,
            delivery: &[("Collect in store", 0)]
        )
    })
}
