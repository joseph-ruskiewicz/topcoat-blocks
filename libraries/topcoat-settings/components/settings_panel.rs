use super::button::{ButtonType, ButtonVariant, button};
use super::input::{InputType, input};
use super::label::label;
use super::select::select;
use super::topcoat_settings::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn settings_panel(
    cx: &Cx,
    data: Preferences,
    /// Heading for this instance.
    #[default("Preferences")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-settings">
            <div class="tools">
                <strong>(title)</strong>
                <output aria-live="polite"></output>
            </div>
            <div class="groups">
                <div class="sections">
                    for section in ["General", "Appearance", "Notifications"] {
                        button(
                            button_type: ButtonType::Button,
                            variant: ButtonVariant::Outline,
                            (section)
                        )
                    }
                </div>
                <div class="panes">
                    label(
                        "Workspace name"
                        input(
                            input_type: InputType::Text,
                            required: true,
                            value: data.name,
                            attrs: attributes! { maxlength="50" }
                        )
                    )
                    label(
                        "Theme"
                        select(
                            for theme in ["System", "Light", "Dark"] {
                                <option selected=(data.theme == theme)>(theme)</option>
                            }
                        )
                    )
                    label(
                        <input type="checkbox" checked=(data.digest)>
                        " Weekly digest"
                    )
                </div>
            </div>
            <div class="tools">
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { data-discard="" },
                    "Discard"
                )
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Primary,
                    attrs: attributes! { class="primary" },
                    "Save changes"
                )
            </div>
        </section>
        (child)
    })
}
