use crate::components::toggle::{ToggleSize, ToggleVariant};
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

/// Axis used for layout and arrow-key navigation.
#[derive(Clone, Copy, Default)]
pub enum ToggleGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Group checkbox toggles for single or multiple selection.
/// Single mode permits clearing the selection
/// unless required is set. Set the group name and give each toggle a value for form submission.
/// Use checked on an item to set the initial selection.
#[component]
pub async fn toggle_group(
    cx: &Cx,
    label: &str,
    #[default] mode: ToggleGroupMode,
    #[default] required: bool,
    #[default] variant: ToggleVariant,
    /// Omit to preserve individual toggle sizes.
    #[into]
    #[default]
    size: Option<ToggleSize>,
    #[into]
    #[default]
    name: String,
    #[default] orientation: ToggleGroupOrientation,
    /// Legacy shorthand for vertical orientation.
    #[default] vertical: bool,
    /// Quarter-rem units. Zero joins the borders.
    #[default(2)] spacing: u8,
    #[default] disabled: bool,
    #[default(true)] loop_focus: bool,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    if !name.is_empty() {
        attrs.insert(cx, "data-name", name);
    }
    let vertical = vertical || matches!(orientation, ToggleGroupOrientation::Vertical);
    let size = size.map(|value| match value {
        ToggleSize::Sm => "sm",
        ToggleSize::Md => "md",
        ToggleSize::Lg => "lg",
    });
    Ok(view! {
        <fieldset
            disabled=(disabled)
            data-size=(size)
            data-outline=((variant == ToggleVariant::Outline).to_string())
            data-loop=(loop_focus.to_string())
            data-spacing=(spacing)
            style=(format!("gap:{}rem", f32::from(spacing) / 4.0))
            aria-label=(label)
            class=(class!("tf-toggle_group", attrs.remove("class")))
            data-multiple=(matches!(mode, ToggleGroupMode::Multiple).to_string())
            data-required=(required.to_string())
            data-vertical=(vertical.to_string())
            (attrs)
        >
            (child)
        </fieldset>
    })
}
