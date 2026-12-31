use crate::components::open_in_chat::open_in_chat;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        open_in_chat(
            prompt: "Explain the difference between a Rust Vec and a slice.",
            destinations: &[
                ("ChatGPT", "https://chatgpt.com/?q={prompt}"),
                ("Claude", "https://claude.ai/new?q={prompt}"),
            ],
            attrs: attributes! { class="max-w-lg" }
        )
    })
}
