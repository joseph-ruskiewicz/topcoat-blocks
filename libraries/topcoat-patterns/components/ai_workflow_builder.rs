use super::workflow_canvas::workflow_canvas;
use super::workflow_connection::workflow_connection;
use super::workflow_controls::workflow_controls;
use super::workflow_edge::workflow_edge;
use super::workflow_node::workflow_node;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

/// Arrange steps on a canvas and connect their inputs and outputs.
#[component]
pub async fn ai_workflow_builder(
    cx: &Cx,
    /// Diagram heading.
    title: &str,
    /// Unique IDs and labels.
    steps: &[(&str, &str)],
    /// Source and target IDs.
    #[default]
    links: &[(&str, &str)],
    /// Start in review mode.
    #[default]
    locked: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tp-pattern" data-slot="ai-workflow-builder">
            <div class="tp-stack">
                <h2>(title)</h2>
                <p>
                    (if locked {
                        "Review the steps. Pan or zoom to inspect connections."
                    } else {
                        "Drag steps to move them. Choose an output, then an input to connect."
                    })
                </p>
                workflow_canvas(
                    label: title,
                    height: 320,
                    read_only: locked,
                    for (i, &(id, name)) in steps.iter().enumerate() {
                        workflow_node(
                            node_id: id,
                            title: name,
                            x: (i as i32) * 230,
                            y: 90,
                            locked: locked
                        )
                    }
                    for &(a, b) in links {
                        workflow_edge(from: a, to: b)
                    }
                    if !locked {
                        workflow_connection(dashed: true)
                    }
                    workflow_controls(show_lock: !locked)
                )
                <output aria-live="polite"></output>
            </div>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const get = selector => root.querySelector(selector);
                    root.addEventListener("workflowconnect",e=>queueMicrotask(()=>{
                        get("output").textContent=e.defaultPrevented?"Link declined":e.detail.from+" → "+e.detail.to;
                    }));
                })();
            "#,
                ))
            </script>
        </section>
    })
}
