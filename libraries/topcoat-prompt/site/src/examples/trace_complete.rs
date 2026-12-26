use crate::components::trace::{TraceStatus, trace, trace_step};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            trace(
                title: "Search the project", summary: "1 of 2 files read",
                status: TraceStatus::Failed, open: false,
                trace_step(title: "Read guide.md", status: TraceStatus::Done)
                trace_step(title: "Read install.md", status: TraceStatus::Failed, "File moved to docs/install.md")
            )
        </div>
    })
}
