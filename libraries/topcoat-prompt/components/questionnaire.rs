use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A labeled fieldset of native choices. Place it in a form and read the submitted values by name.
#[component]
pub async fn questionnaire(
    cx: &Cx,
    /// Question shown as the fieldset legend.
    question: &str,
    /// Form field name.
    name: &str,
    /// Pairs of submitted values and visible labels.
    options: &[(&str, &str)],
    /// Allow multiple selections using checkboxes.
    #[default]
    multiple: bool,
    /// Prevent interaction with this control.
    #[default]
    disabled: bool,
    /// Option values checked initially.
    #[default]
    selected: &[&str],
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <fieldset data-slot="questionnaire" disabled=(disabled)
            class=(class!("grid min-w-0 gap-2 text-sm disabled:opacity-60", attrs.remove("class"))) (attrs)>
            <legend class="mb-3 font-medium">(question)</legend>
            for &(value, text) in options {
                <label class="flex items-center gap-3 rounded-lg border border-border px-3 py-2 hover:bg-muted has-checked:border-primary has-checked:bg-muted">
                    <input type=(if multiple { "checkbox" } else { "radio" }) name=(name) value=(value)
                        class="accent-primary" checked=(selected.contains(&value))>
                    <span>(text)</span>
                </label>
            }
        </fieldset>
    })
}
