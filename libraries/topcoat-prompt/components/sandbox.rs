use super::web_preview::web_preview;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Review generated source, a static preview and build logs in one panel.
#[component]
pub async fn sandbox(
    cx: &Cx,
    title: &str,
    html: &str,
    /// Plain text build output.
    #[default]
    logs: &str,
    /// When present, display the failure instead of the preview.
    #[default]
    error: &str,
    /// Expand the source initially.
    #[default]
    show_source: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <section
            data-slot="sandbox"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            if error.is_empty() {
                web_preview(title: title, html: html, height: 150)
            } else {
                <strong>(title)</strong>
                <pre
                    role="alert"
                    class="whitespace-pre-wrap break-all text-destructive"
                >
                    (error)
                </pre>
            }
            <details open=(show_source)>
                <summary class="cursor-pointer">"Source"</summary>
                <pre class="mt-2 max-h-48 overflow-auto rounded-lg bg-muted p-3">
                    (html)
                </pre>
            </details>
            if !logs.is_empty() {
                <details>
                    <summary class="cursor-pointer">"Build log"</summary>
                    <pre class="mt-2 max-h-48 overflow-auto">(logs)</pre>
                </details>
            }
        </section>
    })
}
