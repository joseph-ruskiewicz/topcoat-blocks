use crate::components::open_in_chat::open_in_chat;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { open_in_chat(prompt: "Write a short release note for these changes.") })
}
