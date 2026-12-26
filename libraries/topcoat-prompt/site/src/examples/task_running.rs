use crate::components::{task::task, trace::{TraceStatus, trace_step}};
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            task(attrs: attributes! { class="max-w-lg" },
                title: "Check article links", elapsed: "1.3 s",
                status: TraceStatus::Running, open: true,
                trace_step(title: "Read 16 links", status: TraceStatus::Done)
                trace_step(title: "Check destinations", status: TraceStatus::Running)
            )
        </div>
    })
}
