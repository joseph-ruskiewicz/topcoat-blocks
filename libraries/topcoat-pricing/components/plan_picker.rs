use super::button::{ButtonType, ButtonVariant, button};
use super::label::label;
use super::topcoat_pricing::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn plan_picker(
    cx: &Cx,
    data: Pricing,
    /// Heading for this instance.
    #[default("Plans")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-pricing">
            <div class="tools">
                <strong>(title)</strong>
                label(
                    <input type="checkbox">
                    "Bill annually"
                )
            </div>
            <div class="plans">
                for (name, monthly, annual) in data.plans.iter() {
                    button(
                        button_type: ButtonType::Button,
                        variant: ButtonVariant::Outline,
                        attrs: attributes! {
                            data-month=(monthly.to_string())
                            data-year=(annual.to_string())
                        },
                        <strong>(name)</strong>
                        <span></span>
                    )
                }
            </div>
            <output aria-live="polite"></output>
        </section>
        (child)
    })
}
