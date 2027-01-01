use topcoat::view::Child;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A corner overlay for a workflow summary, legend or run details.
#[component]
pub async fn workflow_panel(
    cx: &Cx,
    /// Panel heading.
    title: &str,
    /// Anchor on the right.
    #[default]
    right: bool,
    /// Anchor at the bottom.
    #[default]
    bottom: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
    /// Content rendered inside the component.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <aside
            data-slot="workflow-panel"
            class=(class!(
                "absolute z-20 max-w-[80%] rounded-lg border border-border bg-background p-3 text-xs text-foreground shadow-sm",
                attrs.remove("class"),
            ))
            (attrs)
            style=(format!(
                "{}:10px;{}:10px",
                if right { "right" } else { "left" },
                if bottom { "bottom" } else { "top" },
            ))
        >
            <strong class="block">(title)</strong>
            (child)
        </aside>
    })
}
