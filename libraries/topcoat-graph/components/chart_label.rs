use super::chart::percent;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

/// Position a label over a mark inside a relative plot.
#[component]
pub async fn chart_label(
    cx: &Cx,
    /// Horizontal position in plot percentages.
    x: f64,
    /// Vertical position in plot percentages.
    y: f64,
    /// Formatted text to show.
    #[into]
    text: String,
    /// Series index used by the interactive legend.
    #[default]
    series: usize,
) -> Result<impl View> {
    Ok(view! {
        <span
            aria-hidden="true"
            data-chart="value-label"
            data-series=(format!("s{series}"))
            class="pointer-events-none absolute -translate-x-1/2 -translate-y-1/2 rounded bg-background/90 px-1 text-[11px] font-medium whitespace-nowrap text-foreground tabular-nums"
            style=(format!("left:{};top:{}", percent(x), percent(y)))
        >
            (text)
        </span>
    })
}
