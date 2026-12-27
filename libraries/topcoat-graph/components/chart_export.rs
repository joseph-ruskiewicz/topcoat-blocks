use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, component, view},
};

/// Download the chart as an image or export its accessible table.
/// Load crate::components::chart::JS once per page.
#[component]
pub async fn chart_export(
    cx: &Cx,
    /// File name without the extension.
    #[into]
    #[default(String::from("chart"))]
    filename: String,
    /// Offer vector artwork.
    #[default(true)]
    svg: bool,
    /// Offer a double-resolution bitmap.
    #[default(true)]
    png: bool,
    /// Offer the visible range of the data table.
    #[default(true)]
    csv: bool,
    /// Attributes on the wrapper.
    #[default]
    attrs: Attributes,
    /// One figure with its accessible data table.
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div data-chart-export=(filename) class="grid min-w-0 w-full gap-3" (attrs)>
            (child)
            <div
                role="group"
                aria-label="Download chart"
                class="flex flex-wrap items-center justify-end gap-2 text-xs"
            >
                <output class="mr-auto" data-export-status=""></output>
                for (fmt, enabled) in [("SVG", svg), ("PNG", png), ("CSV", csv)] {
                    if enabled {
                        <button
                            type="button"
                            class="rounded-md border px-2.5 py-1.5"
                            data-download=(fmt)
                            aria-label=(format!("Download {fmt}"))
                        >
                            (fmt)
                        </button>
                    }
                }
            </div>
        </div>
    })
}
