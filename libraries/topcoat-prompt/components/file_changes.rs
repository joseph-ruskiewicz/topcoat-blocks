use super::diff::diff;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Review changed paths and expand each file to inspect its patch.
#[component]
pub async fn file_changes(
    cx: &Cx,
    /// (path, status, unified diff).
    files: &[(&str, &str, &str)],
    /// Expand the details initially.
    #[default]
    open: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <section
            data-slot="file-changes"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <strong>
                "Changed files · "
                (files.len())
            </strong>
            #[key(path)]
            for &(path, status, patch) in files {
                <details open=(open) class="min-w-0 border-t border-border pt-2">
                    <summary class="cursor-pointer break-all">
                        <span class="mr-2 rounded bg-muted px-2 py-1 text-xs">
                            (status)
                        </span>
                        <code>(path)</code>
                    </summary>
                    if !patch.is_empty() {
                        <div class="mt-2">diff(patch: patch)</div>
                    } else {
                        <p class="mt-2 text-muted-foreground">
                            "No text diff available."
                        </p>
                    }
                </details>
            }
        </section>
    })
}
