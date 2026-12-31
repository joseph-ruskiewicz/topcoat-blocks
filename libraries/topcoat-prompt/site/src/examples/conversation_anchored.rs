use crate::components::{
    conversation::{conversation, conversation_turn},
    message::{MessageRole, message, message_content},
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="flex h-72 w-full flex-col rounded-xl border">
            conversation(
                anchor_turn: true,
                conversation_turn(
                    message(
                        role: MessageRole::User,
                        message_content("Where should I start?")
                    )
                    message(
                        role: MessageRole::Assistant,
                        message_content("Start with the quickstart.")
                    )
                )
                conversation_turn(
                    message(
                        role: MessageRole::User,
                        message_content("Which command starts the site?")
                    )
                    message(
                        role: MessageRole::Assistant,
                        message_content("Run cargo run from the project root.")
                    )
                )
            )
        </div>
    })
}
