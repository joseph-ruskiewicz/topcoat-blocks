use crate::components::tool_approval::tool_approval;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        tool_approval(
            description: "Saving your decision…",
            approve_label: "Saving…",
            disabled: true
        )
    })
}
