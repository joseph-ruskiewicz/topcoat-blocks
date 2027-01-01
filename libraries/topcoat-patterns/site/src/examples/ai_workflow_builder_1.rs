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
                title: "Draft an answer",
                steps: &[("query", "Question"), ("search", "Search"), ("write", "Draft")],
                links: &[("query", "search"), ("search", "write")]
            )
        },
    )
}
