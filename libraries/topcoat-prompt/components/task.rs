use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, component, view},
};

use super::trace::{TraceStatus, trace};

/// Use trace_step children for live progress and render the current state on each update.
#[component]
pub async fn task(
    cx: &Cx,
    /// Heading shown in the summary.
    title: &str,
    /// Current execution state.
    #[default]
    status: TraceStatus,
    /// Formatted duration shown beside the task.
    #[default]
    elapsed: &str,
    /// Expand the details initially.
    #[default]
    open: bool,
    /// Extra attributes for the outer element.
    #[default]
    attrs: Attributes,
    /// Nested content.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        trace(title: title, status: status, summary: elapsed, open: open, attrs: attrs,
            <div role="log" aria-label=(title) class="grid gap-3">(child)</div>
        )
    })
}
