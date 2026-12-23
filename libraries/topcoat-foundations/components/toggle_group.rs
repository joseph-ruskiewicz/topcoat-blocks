use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};

/// How many toggles may be pressed together.
#[derive(Clone, Copy, Default)]
pub enum ToggleGroupMode {
    #[default]
    Single,
    Multiple,
}

/// Group checkbox toggles for single or multiple selection.
/// Single mode permits clearing the selection
/// unless required is set. Give the toggles a name and values for form submission.
/// Use checked on an item to set the initial selection.
#[component]
pub async fn toggle_group(
    cx: &Cx,
    label: &str,
    #[default] mode: ToggleGroupMode,
    #[default] required: bool,
    #[default] vertical: bool,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            role="group"
            aria-label=(label)
            class=(class!("tf-toggle_group", attrs.remove("class")))
            data-multiple=(matches!(mode, ToggleGroupMode::Multiple).to_string())
            data-required=(required.to_string())
            data-vertical=(vertical.to_string())
            (attrs)
        >
            (child)
        </div>
    })
}
