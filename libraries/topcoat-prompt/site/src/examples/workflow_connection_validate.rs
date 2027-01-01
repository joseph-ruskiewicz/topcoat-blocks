use crate::components::workflow_canvas::workflow_canvas;
use crate::components::workflow_connection::workflow_connection;
use crate::components::workflow_node::workflow_node;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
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
                workflow_connection(
                    label: "Start at Question",
                    dashed: true,
                    attrs: attributes! { class="shadow-sm" }
                )
            )
            <output class="text-sm text-muted-foreground">"Waiting for a link"</output>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    root.addEventListener("workflowconnect", event => {
                        const output = root.querySelector("output");
                        if (event.detail.from !== "ask") event.preventDefault();
                        output.textContent = event.defaultPrevented ? "Start at Question instead." : "Link accepted.";
                    });
                })();
            "#,
                ))
            </script>
        </div>
    })
}
