use crate::components::trace::{TraceStatus, trace, trace_step};
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            trace(attrs: attributes! { class="max-w-lg" },
                title: "Search the project", summary: "3 files matched",
                status: TraceStatus::Running, open: true,
                trace_step(title: "Read guide.md", status: TraceStatus::Done)
                trace_step(title: "Read install.md", status: TraceStatus::Running)
                trace_step(title: "Read examples.md", status: TraceStatus::Pending)
            )
        </div>
    })
}
