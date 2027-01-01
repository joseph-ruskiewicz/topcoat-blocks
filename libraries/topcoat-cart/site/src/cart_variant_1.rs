use crate::components::shopping_cart::shopping_cart;
use crate::components::topcoat_cart::Cart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Cart {
        items: vec![("Desk lamp".into(), 3995, 1)],
    };
    Ok(view! { shopping_cart(data: data, title: "Single item") })
}
