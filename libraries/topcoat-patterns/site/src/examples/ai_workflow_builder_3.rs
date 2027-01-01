use crate::components::ai_workflow_builder::ai_workflow_builder;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            ai_workflow_builder(
                title: "Review pipeline",
                steps: &[("scan", "Check policy"), ("approve", "Approve")],
                links: &[("scan", "approve")],
                locked: true
            )
        },
    )
}
