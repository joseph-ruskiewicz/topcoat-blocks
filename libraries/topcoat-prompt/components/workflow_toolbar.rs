use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A group of workflow actions with keyboard navigation.
#[component]
pub async fn workflow_toolbar(
    cx: &Cx,
    /// Ordered action IDs and captions.
    actions: &[(&str, &str)],
    /// Accessible name.
    #[default("Workflow actions")]
    label: &str,
    /// Disable all actions.
    #[default]
    disabled: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="workflow-toolbar"
            class=(class!(
                "relative z-20 flex w-fit flex-wrap gap-1 rounded-lg border border-border bg-background p-1 text-xs font-medium text-foreground shadow-sm",
                attrs.remove("class"),
            ))
            (attrs)
            role="toolbar"
            aria-label=(label)
        >
            for (i, &(id, text)) in actions.iter().enumerate() {
                <button
                    type="button"
                    disabled=(disabled)
                    data-action=(id)
                    tabindex=(if i == 0 { "0" } else { "-1" })
                    class="rounded-md px-3 py-2 hover:bg-muted disabled:opacity-50"
                >
                    (text)
                </button>
            }
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const buttons = [...root.querySelectorAll("button")];
                    function focus(button) {
                        buttons.forEach(b => b.tabIndex = b === button ? 0 : -1);
                        button.focus();
                    }
                    buttons.forEach((button, i) => {
                        button.onclick = () => {
                            focus(button);
                            root.dispatchEvent(new CustomEvent("workflowaction", {bubbles:true, detail:{action:button.dataset.action}}));
                        };
                        button.onkeydown = e => {
                            const index = {ArrowLeft:i-1, ArrowRight:i+1, Home:0, End:buttons.length-1}[e.key];
                            if (index === undefined) return;
                            e.preventDefault();
                            focus(buttons[(index + buttons.length) % buttons.length]);
                        };
                    });
                })();
            "#,
                ))
            </script>
        </div>
    })
}
