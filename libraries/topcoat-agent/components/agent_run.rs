use super::button::{ButtonType, ButtonVariant, button};
use super::topcoat_agent::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn agent_run(
    cx: &Cx,
    data: AgentRun,
    /// Heading for this instance.
    #[default("Run progress")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-agent">
            <div class="tools">
                <strong>(title)</strong>
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Primary,
                    attrs: attributes! { class="primary" },
                    "Start"
                )
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { class="stop" },
                    "Cancel"
                )
            </div>
            <ol data-count=(data.completed().to_string())>
                for s in data.steps.iter() {
                    <li>(s)</li>
                }
            </ol>
            <output aria-live="polite"></output>
        </section>
        (child)
    })
}
