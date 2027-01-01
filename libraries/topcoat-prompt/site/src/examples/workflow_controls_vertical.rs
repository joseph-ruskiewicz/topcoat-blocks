use crate::components::workflow_canvas::workflow_canvas;
use crate::components::workflow_controls::workflow_controls;
use crate::components::workflow_edge::workflow_edge;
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
            workflow_node(node_id: "ask", title: "Question", status: "Received")
            workflow_node(
                node_id: "reply",
                title: "Write answer",
                status: "Running",
                x: 256,
                y: 48
            )
            workflow_edge(from: "ask", to: "reply")
            workflow_controls(
                vertical: true,
                show_lock: false,
                show_zoom: false,
                attrs: attributes! { class="shadow-sm" }
            )
        )
    })
}
