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
                title: "Build a classifier",
                steps: &[("read", "Read email"), ("tag", "Assign label")]
            )
        },
    )
}
