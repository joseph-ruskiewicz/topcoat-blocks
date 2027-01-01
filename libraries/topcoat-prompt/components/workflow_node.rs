use topcoat::view::Child;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A movable step with a title, run state and optional content.
#[component]
pub async fn workflow_node(
    cx: &Cx,
    /// Stable identifier for edges and events.
    node_id: &str,
    /// Visible step name.
    title: &str,
    /// Horizontal position.
    #[default]
    x: i32,
    /// Vertical position.
    #[default]
    y: i32,
    /// Optional state such as Running or Done.
    #[default]
    status: &str,
    /// Keep the step fixed during editing.
    #[default]
    locked: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
    /// Content rendered inside the component.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <article
            data-slot="workflow-node"
            class=(class!(
                "absolute z-10 w-40 rounded-xl border border-border bg-background p-3 text-sm text-foreground shadow-sm origin-top-left",
                attrs.remove("class"),
            ))
            (attrs)
            data-node=(node_id)
            data-x=(x.to_string())
            data-y=(y.to_string())
            data-locked=(locked.to_string())
            style=(format!("left:{x}px;top:{y}px"))
        >
            <button
                type="button"
                data-select=""
                aria-pressed="false"
                class="block w-full rounded-md text-left font-semibold break-words"
                style="font-size:clamp(14px, 34px - 4.7cqw, 21px);line-height:1.25"
            >
                (title)
            </button>
            if !status.is_empty() {
                <p
                    class="mt-1 text-xs text-muted-foreground"
                    style="font-size:clamp(12px, 30px - 4.2cqw, 18px);line-height:1.25"
                >
                    (status)
                </p>
            }
            (child)
        </article>
    })
}
