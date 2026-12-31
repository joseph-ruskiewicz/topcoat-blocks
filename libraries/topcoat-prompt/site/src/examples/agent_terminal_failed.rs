use crate::components::agent_terminal::agent_terminal;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        agent_terminal(
            command: "cargo check",
            output: "error: missing field name",
            exit_code: Some(101),
            duration: "0.7 s",
            open: true
        )
    })
}
