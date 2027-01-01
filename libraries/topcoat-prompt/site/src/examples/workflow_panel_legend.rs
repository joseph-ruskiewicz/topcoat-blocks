use crate::components::workflow_canvas::workflow_canvas;
use crate::components::workflow_edge::workflow_edge;
use crate::components::workflow_node::workflow_node;
use crate::components::workflow_panel::workflow_panel;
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
            height: 400,
            workflow_node(node_id: "ask", title: "Question", status: "Received")
            workflow_node(node_id: "docs", title: "Search docs", x: 265, y: -60)
            workflow_node(node_id: "help", title: "Ask a human", x: 265, y: 92)
            workflow_edge(from: "ask", to: "docs", label: "Known")
            workflow_edge(from: "ask", to: "help", label: "Other", dashed: true)
            workflow_panel(
                title: "Routes",
                right: true,
                bottom: true,
                attrs: attributes! { class="shadow-sm" },
                <span>"Dashed = fallback"</span>
            )
        )
    })
}
