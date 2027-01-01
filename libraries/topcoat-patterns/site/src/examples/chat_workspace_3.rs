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
                title: "Writing partner",
                welcome: "Paste a draft to get started.",
                sample_reply: "Try leading with the main idea and shortening the first paragraph."
            )
        },
    )
}
