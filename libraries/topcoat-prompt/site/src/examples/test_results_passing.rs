use crate::components::{test_results::{test_results, TestCase}, trace::TraceStatus};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            test_results(suite: "Cart totals", cases: &[
                TestCase { name: "Empty cart", status: TraceStatus::Done, detail: "" },
                TestCase { name: "Member discount", status: TraceStatus::Done, detail: "" },
            ])
        </div>
    })
}
