use crate::components::checkout_review::checkout_review;
use crate::components::topcoat_checkout::Order;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Order {
        subtotal: 4800,
        shipping: vec![("Collect".into(), 0), ("Courier".into(), 850)],
    };
    Ok(view! { checkout_review(data: data, title: "Local delivery") })
}
