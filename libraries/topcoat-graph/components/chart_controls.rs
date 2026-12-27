use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, component, view},
};

/// Attach range selection and linked tooltips to category charts.
/// Load crate::components::chart::JS once per page.
#[component]
pub async fn chart_controls(
    cx: &Cx,
    /// Show draggable start and end handles below the plots.
    #[default(true)]
    brush: bool,
    /// Enable zoom buttons and dragging across a plot.
    #[default(true)]
    zoom: bool,
    /// Link tooltips by category name within this group.
    #[default]
    sync: bool,
    /// Initial number of categories to show, ending at the latest category.
    #[default]
    window: usize,
    /// Attributes on the control group.
    #[default]
    attrs: Attributes,
    /// One or more charts in the same category order.
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-chart-controls=""
            data-window=(window.to_string())
            data-sync=(sync.to_string())
            data-zoom=(zoom.to_string())
            class="grid w-full min-w-0 gap-3"
            (attrs)
        >
            (child)
            if brush || zoom {
                <div data-range-tools="" class="grid gap-2 text-xs">
                    <div class="flex flex-wrap items-center gap-2">
                        <output data-range-label="" class="mr-auto tabular-nums"></output>
                        if zoom {
                            <button
                                class="rounded-md border px-2 py-1 disabled:opacity-40"
                                type="button"
                                data-zoom-out=""
                                aria-label="Zoom out"
                            >
                                "−"
                            </button>
                            <button
                                class="rounded-md border px-2 py-1 disabled:opacity-40"
                                type="button"
                                data-zoom-in=""
                                aria-label="Zoom in"
                            >
                                "+"
                            </button>
                        }
                        <button
                            class="rounded-md border px-2 py-1 disabled:opacity-40"
                            type="button"
                            data-reset=""
                        >
                            "Reset"
                        </button>
                    </div>
                    if brush {
                        <div data-brush="" class="relative h-10">
                            <svg
                                viewBox="0 0 100 32"
                                preserveAspectRatio="none"
                                aria-hidden="true"
                                class="absolute inset-0 size-full"
                            >
                                <path fill="currentColor" opacity="0.18"></path>
                                <rect fill="currentColor" opacity="0.12" y="0" height="32"></rect>
                            </svg>
                            <input
                                aria-label="Range start"
                                data-start=""
                                type="range"
                                min="0"
                                step="1"
                            >
                            <input
                                aria-label="Range end"
                                data-end=""
                                type="range"
                                min="0"
                                step="1"
                            >
                        </div>
                    }
                </div>
            }
        </div>
    })
}
