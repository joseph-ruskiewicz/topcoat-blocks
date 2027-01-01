use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A line between two workflow steps that follows them as they move.
#[component]
pub async fn workflow_edge(
    cx: &Cx,
    /// Source node ID.
    from: &str,
    /// Destination node ID.
    to: &str,
    /// Text at the center of the path.
    #[default]
    label: &str,
    /// Draw a straight line.
    #[default]
    straight: bool,
    /// Use a dashed stroke.
    #[default]
    dashed: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <svg
            data-slot="workflow-edge"
            class=(class!(
                "absolute inset-0 h-full w-full pointer-events-none text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
            data-from=(from)
            data-to=(to)
            data-straight=(straight.to_string())
            role="img"
            aria-label=(format!("{from} to {to} {label}"))
        >
            <path
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-dasharray=(if dashed { "5 4" } else { "none" })
            ></path>
            <path fill="currentColor" d="M0 0 L-9 -5 L-9 5 Z"></path>
            if !label.is_empty() {
                <text
                    text-anchor="middle"
                    fill="currentColor"
                    font-size="12"
                    font-weight="600"
                    style="paint-order:stroke;stroke:var(--background,Canvas);stroke-width:5;stroke-linejoin:round"
                >
                    (label)
                </text>
            }
        </svg>
    })
}
