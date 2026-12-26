use crate::components::tool_call::{ToolStatus, tool_call_header};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="w-full max-w-lg">
            <details open=(true) class="group/tool rounded-lg border border-border p-3">
                tool_call_header(name: "read_file", status: ToolStatus::Completed)
                <dl class="grid grid-cols-2 gap-2 border-t border-border p-3 text-sm">
                    <dt>"File"</dt><dd>"guide.md"</dd>
                    <dt>"Lines read"</dt><dd>"42"</dd>
                </dl>
            </details>
        </div>
    })
}
