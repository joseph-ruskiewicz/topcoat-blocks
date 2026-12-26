use crate::components::stack_trace::stack_trace;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            stack_trace(message: "The job ended before a report arrived.", frames: &[], open: true)
        </div>
    })
}
