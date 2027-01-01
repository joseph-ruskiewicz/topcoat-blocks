use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// An interactive connection from an output to another workflow step.
#[component]
pub async fn workflow_connection(
    cx: &Cx,
    /// Instruction shown before picking a source.
    #[default("Choose an output")]
    label: &str,
    /// Use a dashed line while connecting.
    #[default]
    dashed: bool,
    /// Prevent creating new links.
    #[default]
    disabled: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="workflow-connection"
            class=(class!(
                "absolute inset-0 pointer-events-none text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
            data-disabled=(disabled.to_string())
            data-hint=(label)
        >
            <svg class="absolute inset-0 h-full w-full">
                <path
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-dasharray=(if dashed { "5 4" } else { "none" })
                ></path>
            </svg>
            <span
                role="status"
                class="absolute bottom-2 left-3 rounded-md bg-background px-2 py-1 text-xs"
            >
                (if disabled { "Connections disabled" } else { label })
            </span>
        </div>
    })
}
