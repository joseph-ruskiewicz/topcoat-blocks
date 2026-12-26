use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};

/// A labeled model picker that accepts native options and provider groups.
#[component]
pub async fn model_selector(
    cx: &Cx,
    /// Accessible name for the selector.
    #[default("Model")]
    label: &str,
    /// Form field name.
    #[default]
    name: &str,
    /// Model options, optionally grouped with optgroup.
    child: Child<'_>,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    if !name.is_empty() {
        attrs.insert(cx, "name", name.to_owned());
    }
    Ok(view! {
        <select
            data-slot="model-selector"
            aria-label=(label)
            class=(class!(
                "h-8 max-w-full rounded-lg border border-border bg-background px-2 text-sm focus-visible:ring-2 focus-visible:ring-ring",
                attrs.remove("class"),
            ))
            (attrs)
        >
            (child)
        </select>
    })
}

/// A separate reasoning budget. Offer only levels supported by the active model.
#[component]
pub async fn effort_selector(
    cx: &Cx,
    /// Accessible name of the control.
    #[default("Reasoning effort")]
    label: &str,
    /// Form field name.
    #[default("effort")]
    name: &str,
    /// Prevent interaction with this control.
    #[default]
    disabled: bool,
    /// Extra attributes for the outer element.
    #[default]
    attrs: Attributes,
    /// Nested content.
    child: Child<'_>,
) -> Result<impl View> {
    let mut attrs = attrs;
    if disabled {
        attrs.insert(cx, "disabled", true);
    }
    Ok(view! { model_selector(label: label, name: name, attrs: attrs, (child)) })
}
