use crate::components::{test_results::{test_results, TestCase}, trace::TraceStatus};
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            test_results(open: true, attrs: attributes! { class="max-w-lg" }, suite: "Cart totals", cases: &[
                TestCase { name: "Empty cart", status: TraceStatus::Done, detail: "" },
                TestCase { name: "Member discount", status: TraceStatus::Failed, detail: "Expected $18.00, received $20.00" },
            ])
        </div>
    })
}
