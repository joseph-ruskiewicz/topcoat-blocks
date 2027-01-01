use crate::components::workflow_canvas::workflow_canvas;
use crate::components::workflow_edge::workflow_edge;
use crate::components::workflow_node::workflow_node;
use crate::components::workflow_panel::workflow_panel;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        workflow_canvas(
            label: "Answer pipeline",
            height: 340,
            workflow_node(node_id: "ask", title: "Question", status: "Received")
            workflow_node(
                node_id: "reply",
                title: "Write answer",
                status: "Running",
                x: 256,
                y: 48
            )
            workflow_edge(from: "ask", to: "reply")
            workflow_panel(title: "Run 42", <span>"1 of 2 steps complete"</span>)
        )
    })
}
