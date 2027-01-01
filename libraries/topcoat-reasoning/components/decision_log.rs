use super::button::{ButtonType, ButtonVariant, button};
use super::input::{InputType, input};
use super::topcoat_reasoning::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn decision_log(
    cx: &Cx,
    data: DecisionLog,
    /// Heading for this instance.
    #[default("Decision summary")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-reasoning">
            <div class="tools">
                <strong>(title)</strong>
                input(
                    input_type: InputType::Search,
                    placeholder: "Find evidence",
                    attrs: attributes! { aria-label="Find evidence" }
                )
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    "Expand all"
                )
            </div>
            for (name, text) in data.entries.iter() {
                decision_entry(name: name, text: text)
            }
            <output></output>
        </section>
        (child)
    })
}

/// Render one entry using the same markup as the full block.
#[component]
pub async fn decision_entry(cx: &Cx, name: &str, text: &str) -> Result<impl View> {
    Ok(view! {
        <details>
            <summary>(name)</summary>
            <p>(text)</p>
        </details>
    })
}
