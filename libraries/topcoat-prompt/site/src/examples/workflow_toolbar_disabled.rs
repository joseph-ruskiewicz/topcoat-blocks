use crate::components::workflow_toolbar::workflow_toolbar;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        workflow_toolbar(
            actions: &[("save", "Saving…"), ("undo", "Undo")],
            label: "Edit workflow",
            disabled: true,
            attrs: attributes! { class="shadow-sm" }
        )
    })
}
