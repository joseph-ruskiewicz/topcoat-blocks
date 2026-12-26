use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

use super::trace::{TraceStatus, trace, trace_step};

/// A sequence of (label, status) pairs in the order supplied by your app.
#[component]
pub async fn queue(
    cx: &Cx,
    /// Ordered pairs of item labels and current states.
    items: &[(&str, TraceStatus)],
    /// Heading shown in the summary.
    #[default("Queue")]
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
                if done < items.len() {
                    <h4 class="text-xs font-medium text-muted-foreground">"Remaining"</h4>
                    for &(text, state) in items {
                        if state != TraceStatus::Done { trace_step(title: text, status: state) }
                    }
                }
                if done > 0 {
                    <details>
                        <summary class="cursor-pointer text-xs font-medium text-muted-foreground">"Completed ("(done)")"</summary>
                        <div class="mt-2 grid gap-2">
                            for &(text, state) in items {
                                if state == TraceStatus::Done { trace_step(title: text, status: state) }
                            }
                        </div>
                    </details>
                }
            }
        )
    })
}
