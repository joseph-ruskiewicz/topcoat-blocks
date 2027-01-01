use super::button::{ButtonType, ButtonVariant, button};
use super::label::label;
use super::select::select;
use super::topcoat_artifacts::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn artifact_viewer(
    cx: &Cx,
    data: Artifacts,
    /// Heading for this instance.
    #[default("Revisions")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-artifacts">
            <div class="tools">
                <strong>(title)</strong>
                select(
                    attrs: attributes! { aria-label="Revision" },
                    for (i, (name, _)) in data.items.iter().enumerate() {
                        <option selected=(i == data.active)>(name)</option>
                    }
                )
                label(
                    <input type="checkbox">
                    "Compare"
                )
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    "Save text"
                )
            </div>
            <div class="sheets">
                for (_, text) in data.items.iter() {
                    <pre>(text)</pre>
                }
            </div>
        </section>
        (child)
    })
}
