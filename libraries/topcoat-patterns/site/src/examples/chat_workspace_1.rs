use crate::components::chat_workspace::chat_workspace;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            chat_workspace(
                title: "Research assistant",
                welcome: "What should we investigate?",
                prompts: &["Find sources", "Summarize the findings"],
                sample_reply: "I would start with the original study and its supporting data."
            )
        },
    )
}
