use super::button::{ButtonType, ButtonVariant, button};
use super::label::label;
use super::select::select;
use super::topcoat_checkout::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn checkout_review(
    cx: &Cx,
    data: Order,
    /// Heading for this instance.
    #[default("Order summary")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-checkout">
            <div class="tools">
                <strong>(title)</strong>
                <output data-total=(data.subtotal.to_string())></output>
            </div>
            <div class="review">
                label(
                    "Delivery "
                    select(
                        for (name, cost) in data.shipping.iter() {
                            <option value=(cost.to_string())>(name)</option>
                        }
                    )
                )
                <p aria-live="polite"></p>
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Primary,
                    attrs: attributes! { class="primary" },
                    "Review"
                )
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { class="back" hidden=(true) },
                    "Edit"
                )
            </div>
        </section>
        (child)
    })
}
