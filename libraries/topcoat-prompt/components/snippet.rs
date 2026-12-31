use super::copy_button::copy_button;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A copyable command or short piece of code.
#[component]
pub async fn snippet(
    cx: &Cx,
    /// The value to display and copy.
    text: &str,
    /// An optional shell prompt, excluded from the clipboard.
    #[default]
    prompt: &str,
    /// Accessible name for the copy action.
    #[default("Copy snippet")]
    label: &str,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="snippet"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <div class="flex min-w-0 items-center gap-3">
                <span aria-hidden="true" class="text-muted-foreground empty:hidden">
                    (prompt)
                </span>
                <code class="min-w-0 flex-1 overflow-auto whitespace-pre">(text)</code>
                copy_button(text: text, label: label)
            </div>
        </div>
    })
}
