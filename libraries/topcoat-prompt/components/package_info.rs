use super::snippet::snippet;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Package name, installed version, update and installation command.
#[component]
pub async fn package_info(
    cx: &Cx,
    name: &str,
    version: &str,
    /// Available version, if known.
    #[default]
    latest: &str,
    /// Optional package summary.
    #[default]
    description: &str,
    /// The command to copy, without a shell prompt.
    #[default]
    command: &str,
    /// License identifier for this release.
    #[default]
    license: &str,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <article
            data-slot="package-info"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <div class="flex flex-wrap items-center gap-2">
                <strong class="break-all">(name)</strong>
                <code>(version)</code>
                if !latest.is_empty() && latest != version {
                    <span class="rounded bg-muted px-2 py-1 text-xs">
                        "Update to "
                        (latest)
                    </span>
                }
                <span class="ml-auto text-xs text-muted-foreground">(license)</span>
            </div>
            if !description.is_empty() {
                <p>(description)</p>
            }
            if !command.is_empty() {
                snippet(text: command, prompt: "$", label: "Copy install command")
            }
        </article>
    })
}
