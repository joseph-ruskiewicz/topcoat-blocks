use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Inspect configuration names and whether each setting is present.
#[component]
pub async fn environment_variables(
    cx: &Cx,
    /// Public values only. An empty value represents a redacted secret.
    entries: &[(&str, Option<&str>)],
    /// Heading for this set of settings.
    #[default("Environment")]
    title: &str,
    /// Start with public values visible.
    #[default]
    open: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <section
            data-slot="environment-variables"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <strong>(title)</strong>
            if entries.is_empty() {
                <p>"No variables configured."</p>
            }
            for &(key, value) in entries {
                <div
                    class="flex flex-wrap items-center justify-between gap-2 border-t border-border pt-2"
                >
                    <code class="break-all">(key)</code>
                    match value {
                        None => {
                            <span class="text-destructive">"Missing"</span>
                        }
                        Some("") => {
                            <span>"Secret configured"</span>
                        }
                        Some(text) => {
                            <details open=(open)>
                                <summary class="cursor-pointer">"Public value"</summary>
                                <code class="break-all">(text)</code>
                            </details>
                        }
                    }
                </div>
            }
        </section>
    })
}
