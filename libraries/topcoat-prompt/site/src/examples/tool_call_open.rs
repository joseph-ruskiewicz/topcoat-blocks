use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

use crate::components::tool_call::{
    ToolStatus, tool_call, tool_call_input, tool_call_output,
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        tool_call(
            name: "send_email",
            status: ToolStatus::Error,
            open: true,
            tool_call_input(
                "{ \"to\": \"ana@example.com\", \"subject\": \"Lisbon plans\" }"
            )
            tool_call_output(error: true, "The mail server refused the connection.")
        )
    })
}
