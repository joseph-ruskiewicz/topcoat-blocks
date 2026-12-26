use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

use super::trace::{TraceStatus, trace, trace_step};

/// A sequence of (label, status) pairs in the order supplied by your app.
#[component]
pub async fn plan(
    cx: &Cx,
    /// Ordered pairs of item labels and current states.
    items: &[(&str, TraceStatus)],
    /// Heading shown in the summary.
    #[default("Plan")]
    title: &str,
    /// Expand the details initially.
    #[default(true)]
    open: bool,
    /// Extra attributes for the outer element.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    let done = items
        .iter()
        .filter(|(_, state)| *state == TraceStatus::Done)
        .count();
    let status = if items.iter().any(|(_, state)| *state == TraceStatus::Failed) {
        TraceStatus::Failed
    } else if done == items.len() && done > 0 {
        TraceStatus::Done
    } else if items
        .iter()
        .any(|(_, state)| *state == TraceStatus::Running)
    {
        TraceStatus::Running
    } else {
        TraceStatus::Pending
    };
    let summary = format!("{done} of {} complete", items.len());
    Ok(view! {
        trace(title: title, status: status, summary: &summary, open: open, attrs: attrs,
            if items.is_empty() {
                <p class="text-muted-foreground">"No items yet."</p>
            } else {
                <progress aria-label=(title) value=(done) max=(items.len()) class="h-1.5 w-full accent-primary"></progress>
                for &(text, state) in items {
                    trace_step(title: text, status: state)
                }
            }
        )
    })
}
