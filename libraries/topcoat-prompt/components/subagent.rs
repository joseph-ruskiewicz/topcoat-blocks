use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, component, view},
};

use super::trace::{TraceStatus, trace};

/// A delegated run with nested calls and an optional result.
#[component]
pub async fn subagent(
    cx: &Cx,
    /// Display name of the delegated agent.
    name: &str,
    /// Work assigned to this agent.
    assignment: &str,
    /// Current execution state.
    #[default]
    status: TraceStatus,
    /// Output of the delegated work.
    #[default]
    result: &str,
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
        trace(title: name, summary: assignment, status: status, open: open, attrs: attrs,
            (child)
            if !result.is_empty() {
                <p class="rounded-md bg-muted p-3 wrap-anywhere"><strong>"Result · "</strong>(result)</p>
            }
        )
    })
}
