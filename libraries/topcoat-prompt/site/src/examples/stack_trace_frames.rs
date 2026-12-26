use crate::components::stack_trace::stack_trace;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            stack_trace(attrs: attributes! { class="max-w-lg" },
                title: "Read configuration", message: "Missing field: region", open: true,
                frames: &[("parse_config", "config.rs:42"), ("load_workspace", "workspace.rs:18")],
            )
        </div>
    })
}
