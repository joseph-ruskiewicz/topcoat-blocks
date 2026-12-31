use crate::components::agent_terminal::agent_terminal;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        agent_terminal(
            attrs: attributes! { class="max-w-xl" },
            command: "cargo test",
            output: "Running 24 tests\n24 passed",
            exit_code: Some(0),
            duration: "1.4 s",
            open: true
        )
    })
}
