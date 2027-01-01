use crate::components::workflow_canvas::workflow_canvas;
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
                workflow_node(node_id: "ask", title: "Question", status: "Received")
                workflow_node(
                    node_id: "reply",
                    title: "Write answer",
                    status: "Running",
                    x: 256,
                    y: 48
                )
            )
            <output class="text-sm text-muted-foreground">"Select a step"</output>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    root.addEventListener("workflowselect", event => {
                        const output = root.querySelector("output");
                        output.textContent = "Selected " + event.detail.id;
                    });
                })();
            "#,
                ))
            </script>
        </div>
    })
}
