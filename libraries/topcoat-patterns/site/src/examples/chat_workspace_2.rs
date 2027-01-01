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
                title: "Support",
                welcome: "How can we help?",
                prompts: &["Track an order", "Start a return"],
                sample_reply: "Open Orders and choose the purchase you need help with."
            )
        },
    )
}
