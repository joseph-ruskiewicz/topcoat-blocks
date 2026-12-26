use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

use super::trace::{TraceStatus, trace};

/// Render a public error message and an ordered list of (function, location) frames.
#[component]
pub async fn stack_trace(
    cx: &Cx,
    /// Public error summary.
    message: &str,
    /// Ordered pairs of function names and source locations.
    frames: &[(&str, &str)],
    /// Heading shown in the summary.
    #[default("Tool error")]
    title: &str,
    /// Expand the details initially.
    #[default]
    open: bool,
    /// Extra attributes for the outer element.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        trace(title: title, summary: message, status: TraceStatus::Failed, open: open, attrs: attrs,
            if frames.is_empty() { <p class="text-muted-foreground">"No frames available."</p> }
            <ol class="grid min-w-0 gap-3 font-mono text-xs">
                for &(function, location) in frames {
                    <li class="wrap-anywhere">
                        <strong>(function)</strong>
                        <span class="block text-muted-foreground">(location)</span>
                    </li>
                }
            </ol>
        )
    })
}
