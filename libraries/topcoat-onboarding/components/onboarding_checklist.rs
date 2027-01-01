use super::button::{ButtonType, ButtonVariant, button};
use super::label::label;
use super::topcoat_onboarding::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn onboarding_checklist(
    cx: &Cx,
    data: Checklist,
    /// Heading for this instance.
    #[default("Getting started")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-onboarding">
            <div class="tools">
                <strong>(title)</strong>
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { data-reset="" },
                    "Reset"
                )
            </div>
            <div class="steps" data-done=(data.done().to_string())>
                <output aria-live="polite"></output>
                <progress></progress>
                for s in data.steps {
                    label(
                        <input type="checkbox">
                        (s)
                    )
                }
            </div>
        </section>
        (child)
    })
}
