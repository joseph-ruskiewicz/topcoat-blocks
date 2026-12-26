use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};

/// Public progress reported by an agent or a tool.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TraceStatus {
    #[default]
    Pending,
    Running,
    Done,
    Failed,
}

impl TraceStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }
}

/// An expandable summary with a textual status and a slot for events.
#[component]
pub async fn trace(
    cx: &Cx,
    /// Heading shown in the summary.
    title: &str,
    /// Current execution state.
    #[default]
    status: TraceStatus,
    /// Short description visible when collapsed.
    #[default]
    summary: &str,
    /// Expand the details initially.
    #[default]
    open: bool,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
    /// Nested content.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <details data-slot="trace" open=(open)
            class=(class!("w-full min-w-0 rounded-xl border border-border bg-card text-sm text-card-foreground", attrs.remove("class"))) (attrs)>
            <summary class="cursor-pointer rounded-xl px-4 py-3 focus-visible:ring-2 focus-visible:ring-ring">
                <span class="font-medium wrap-anywhere">(title)</span>
                <span class="ml-2 text-xs text-muted-foreground">(status.label())</span>
                if !summary.is_empty() {
                    <span class="block mt-1 text-xs text-muted-foreground wrap-anywhere">(summary)</span>
                }
            </summary>
            <div class="grid min-w-0 gap-3 border-t border-border px-4 py-3">(child)</div>
        </details>
    })
}

/// One event with optional details, such as an output or a link.
#[component]
pub async fn trace_step(
    cx: &Cx,
    /// Heading shown in the summary.
    title: &str,
    /// Current execution state.
    #[default]
    status: TraceStatus,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
    /// Nested content.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    let tone = match status {
        TraceStatus::Pending => "bg-muted-foreground/50",
        TraceStatus::Running => "bg-primary motion-safe:animate-pulse",
        TraceStatus::Done => "bg-emerald-600",
        TraceStatus::Failed => "bg-destructive",
    };
    Ok(view! {
        <div data-slot="trace-step" class=(class!("min-w-0 text-sm", attrs.remove("class"))) (attrs)>
            <div class="flex items-center gap-2">
                <span aria-hidden="true" class=(class!("size-2 shrink-0 rounded-full", tone))></span>
                <span class="min-w-0 flex-1 wrap-anywhere">(title)</span>
                <span class="text-xs text-muted-foreground">(status.label())</span>
            </div>
            <div class="ml-4 text-xs text-muted-foreground wrap-anywhere empty:hidden">(child)</div>
        </div>
    })
}
