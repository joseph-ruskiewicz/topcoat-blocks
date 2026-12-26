use crate::components::{subagent::subagent, trace::{TraceStatus, trace_step}};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            subagent(
                name: "Accessibility reviewer", assignment: "Check the checkout form", result: "All fields have accessible names.",
                status: TraceStatus::Done, open: false,
                trace_step(title: "Inspect form labels", status: TraceStatus::Done)
                trace_step(title: "Verify accessible names", status: TraceStatus::Done)
            )
        </div>
    })
}
