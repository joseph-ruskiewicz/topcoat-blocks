use super::button::{ButtonType, ButtonVariant, button};
use super::input::{InputType, input};
use super::label::label;
use super::topcoat_cart::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn shopping_cart(
    cx: &Cx,
    data: Cart,
    /// Heading for this instance.
    #[default("Your cart")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-cart">
            <div class="tools">
                <strong>(title)</strong>
                <output aria-live="polite"></output>
            </div>
            for (name, cents, qty) in data.items.iter() {
                cart_item(name: name, cents: *cents, qty: *qty)
            }
        </section>
        (child)
    })
}

/// Render one entry using the same markup as the full block.
#[component]
pub async fn cart_item(cx: &Cx, name: &str, cents: u32, qty: u8) -> Result<impl View> {
    Ok(view! {
        <div class="item" data-price=(cents.to_string())>
            <strong>(name)</strong>
            label(
                "Qty "
                input(
                    input_type: InputType::Number,
                    value: qty.to_string(),
                    attrs: attributes! { min="0" max="99" }
                )
            )
            <span></span>
            button(
                button_type: ButtonType::Button,
                variant: ButtonVariant::Outline,
                "Remove"
            )
        </div>
    })
}
