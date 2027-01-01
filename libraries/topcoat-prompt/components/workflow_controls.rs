use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Zoom, fit and lock controls for a workflow canvas.
#[component]
pub async fn workflow_controls(
    cx: &Cx,
    /// Stack the controls.
    #[default]
    vertical: bool,
    /// Include the edit lock.
    #[default(true)]
    show_lock: bool,
    /// Display the current zoom percentage.
    #[default(true)]
    show_zoom: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="workflow-controls"
            class=(class!(
                "absolute bottom-2 right-2 z-20 flex items-center rounded-lg border border-border bg-background p-1 text-xs text-foreground shadow-sm",
                attrs.remove("class"),
            ))
            (attrs)
            role="group"
            aria-label="Diagram controls"
            style=(if vertical { "flex-direction:column" } else { "flex-direction:row" })
        >
            <button
                type="button"
                data-command="out"
                aria-label="Zoom out"
                class="size-8"
            >
                "−"
            </button>
            if show_zoom {
                <span data-zoom="" class="text-xs tabular-nums">"100%"</span>
            }
            <button type="button" data-command="in" aria-label="Zoom in" class="size-8">
                "+"
            </button>
            <button type="button" data-command="fit" class="px-2 py-1">"Fit"</button>
            if show_lock {
                <button
                    type="button"
                    data-command="lock"
                    aria-pressed="false"
                    class="px-2 py-1"
                >
                    "Lock"
                </button>
            }
        </div>
    })
}
