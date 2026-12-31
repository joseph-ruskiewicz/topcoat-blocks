use crate::components::tool_call::{ToolStatus, tool_call};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full gap-2">
            #[key(status as u8)]
            for status in [
                ToolStatus::AwaitingApproval,
                ToolStatus::Approved,
                ToolStatus::Denied,
                ToolStatus::Cancelled,
            ] {
                tool_call(name: "search", status: status)
            }
        </div>
    })
}
