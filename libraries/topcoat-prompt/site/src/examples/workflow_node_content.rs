use crate::components::workflow_canvas::workflow_canvas;
use crate::components::workflow_node::workflow_node;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        workflow_canvas(
            label: "Answer pipeline",
            workflow_node(
                node_id: "search",
                title: "Search docs",
                status: "3 matches",
                attrs: attributes! { class="shadow-sm" },
                <progress class="mt-2 w-full" max="100" value="84"></progress>
            )
        )
    })
}
