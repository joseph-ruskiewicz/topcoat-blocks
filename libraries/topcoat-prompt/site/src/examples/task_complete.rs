use crate::components::{task::task, trace::{TraceStatus, trace_step}};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            task(
                title: "Check article links", elapsed: "4.2 s",
                status: TraceStatus::Done, open: false,
                trace_step(title: "Read 16 links", status: TraceStatus::Done)
                trace_step(title: "Check destinations", status: TraceStatus::Done)
            )
        </div>
    })
}
