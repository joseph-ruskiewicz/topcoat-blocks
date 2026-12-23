use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};

/// Direction in which adjacent controls are joined.
#[derive(Clone, Copy, Default)]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Join independent actions or controls under one accessible label.
#[component]
pub async fn button_group(
    cx: &Cx,
    label: &str,
    #[default] orientation: ButtonGroupOrientation,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!("tf-button_group", attrs.remove("class")))
            data-orientation=(match orientation {
                ButtonGroupOrientation::Horizontal => "horizontal",
                ButtonGroupOrientation::Vertical => "vertical",
            })
            role="group"
            aria-label=(label)
            (attrs)
        >
            (child)
        </div>
    })
}

/// A decorative divider perpendicular to the group's orientation.
#[component]
pub async fn button_group_separator(cx: &Cx, #[default] attrs: Attributes) -> Result<impl View> {
    Ok(view! { <span data-group-separator="" aria-hidden="true" (attrs)></span> })
}

/// A non-interactive label or value placed between actions.
#[component]
pub async fn button_group_text(
    cx: &Cx,
    #[default] child: Child<'_>,
    #[default] attrs: Attributes,
) -> Result<impl View> {
    Ok(view! { <span data-button-text="" (attrs)>(child)</span> })
}
