use super::button::{ButtonType, ButtonVariant, button};
use super::input::{InputType, input};
use super::label::label;
use super::select::select;
use super::topcoat_report::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn print_report(
    cx: &Cx,
    data: Report,
    /// Heading for this instance.
    #[default("Print layout")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-report">
            <div class="tools">
                <strong>(title)</strong>
                select(
                    attrs: attributes! { aria-label="Paper size" },
                    <option>"A4"</option>
                    <option>"Letter"</option>
                )
                select(
                    attrs: attributes! { aria-label="Orientation" },
                    <option>"Portrait"</option>
                    <option>"Landscape"</option>
                )
                label(
                    "Rows "
                    input(
                        input_type: InputType::Number,
                        value: data.per_page.get().min(12).to_string(),
                        attrs: attributes! { min="1" max="12" }
                    )
                )
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Primary,
                    attrs: attributes! { class="primary" },
                    "Print / Save PDF"
                )
            </div>
            <div hidden=(true) data-title=(data.title) data-footer=(data.footer)>
                for (label, value) in data.rows {
                    <i data-label=(label) data-value=(value)></i>
                }
            </div>
            <div class="sheets"></div>
        </section>
        (child)
    })
}
