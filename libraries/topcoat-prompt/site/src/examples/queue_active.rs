use crate::components::{queue::queue, trace::TraceStatus};
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            queue(open: true, attrs: attributes! { class="max-w-lg" }, title: "Prepare the release", items: &[
                ("Check the changelog", TraceStatus::Done),
                ("Run the test suite", TraceStatus::Running),
                ("Publish the build", TraceStatus::Pending),
            ])
        </div>
    })
}
