use crate::components::workflow_canvas::workflow_canvas;
use crate::components::workflow_edge::workflow_edge;
use crate::components::workflow_node::workflow_node;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full gap-2">
            workflow_canvas(
                label: "Answer pipeline",
                workflow_node(
                    node_id: "ask",
                    title: "Question",
                    status: "Pinned",
                    locked: true
                )
                workflow_node(
                    node_id: "reply",
                    title: "Write answer",
                    status: "Running",
                    x: 256,
                    y: 48
                )
                workflow_edge(from: "ask", to: "reply")
            )
            <output class="text-sm text-muted-foreground">"Move Write answer"</output>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    root.addEventListener("workflowmove", event => {
                        const output = root.querySelector("output");
                        output.textContent = event.detail.id + " at " + event.detail.x + ", " + event.detail.y;
                    });
                })();
            "#,
                ))
            </script>
        </div>
    })
}
