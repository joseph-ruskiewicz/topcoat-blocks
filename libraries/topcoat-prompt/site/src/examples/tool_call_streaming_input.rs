use crate::components::tool_call::{ToolStatus, tool_call, tool_call_input};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        tool_call(
            name: "search",
            status: ToolStatus::StreamingInput,
            open: true,
            tool_call_input("rust doc…")
        )
    })
}
