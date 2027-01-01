use crate::components::workflow_toolbar::workflow_toolbar;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full gap-2">
            workflow_toolbar(
                actions: &[("run", "Run"), ("stop", "Stop"), ("reset", "Reset")]
            )
            <output class="text-sm text-muted-foreground">"Ready"</output>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    root.addEventListener("workflowaction", event => {
                        const output = root.querySelector("output");
                        output.textContent = {run:"Running locally",stop:"Stopped",reset:"Ready"}[event.detail.action];
                    });
                })();
            "#,
                ))
            </script>
        </div>
    })
}
