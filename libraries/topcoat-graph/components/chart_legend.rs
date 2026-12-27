use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

/// A row of color swatches and names, one per series or slice, that wraps onto more
/// lines when it runs out of room.
///
/// The legend is visible text that assistive technology reads too, so a chart with a
/// legend announces its series' names before its data table.
///
/// ```ignore
/// view! {
///     chart_legend(items: vec![
///         ("Wins".to_owned(), series_color(0, None)),
///         ("Losses".to_owned(), series_color(1, None)),
///     ])
/// }
/// ```
#[component]
pub async fn chart_legend(
    cx: &Cx,
    /// Toggle marks bearing the corresponding zero-based data-series index.
    #[default]
    interactive: bool,
    /// Each entry's name and CSS color, in order.
    items: Vec<(String, String)>,
) -> Result<impl View> {
    // Only numeric indices enter the selectors. Scope the checkbox to its own figure.
    let rules = if interactive {
        (0..items.len())
            .map(|i| {
                let unchecked = format!("[data-toggle=s{i}]:not(:checked)");
                format!("[role=figure]:has({unchecked}) [data-series=s{i}]{{display:none}}")
            })
            .collect::<String>()
    } else {
        String::new()
    };
    Ok(view! {
        if interactive {
            <style>(rules)</style>
        }
        <ul
            data-chart="legend"
            class="flex flex-wrap items-center justify-center gap-x-4 gap-y-1"
        >
            for (index, (name, color)) in items.into_iter().enumerate() {
                <li data-chart="legend-item" class="flex items-center gap-1.5">
                    if interactive {
                        <label
                            class="flex cursor-pointer items-center gap-1.5 has-[:not(:checked)]:opacity-60"
                        >
                            <input
                                type="checkbox"
                                checked=(true)
                                data-toggle=(format!("s{index}"))
                                style=(format!("accent-color:{color}"))
                            >
                            (name)
                        </label>
                    } else {
                        <span
                            aria-hidden="true"
                            class="size-2.5 shrink-0 rounded-[2px]"
                            style=(format!("background:{color}"))
                        ></span>
                        <span>(name)</span>
                    }
                </li>
            }
        </ul>
    })
}
