use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// The button value is the application checkpoint ID. Bind a restore handler through button_attrs.
#[component]
pub async fn checkpoint(
    cx: &Cx,
    /// Checkpoint ID passed as the restore button value.
    id: &str,
    /// Description of the saved state.
    title: &str,
    /// Text on the restore button.
    #[default("Restore")]
    label: &str,
    /// Prevent interaction with this control.
    #[default]
    disabled: bool,
    /// Attributes and event handlers for the restore button.
    #[default]
    button_attrs: Attributes,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div data-slot="checkpoint" class=(class!("flex w-full items-center gap-3 text-xs text-muted-foreground", attrs.remove("class"))) (attrs)>
            <span class="wrap-anywhere">(title)</span>
            <span aria-hidden="true" class="flex-1 border-t border-dashed border-border"></span>
            <button type="button" value=(id) disabled=(disabled)
                class="rounded-lg border border-border px-3 py-1.5 font-medium text-foreground hover:bg-muted disabled:opacity-50" (button_attrs)>(label)</button>
        </div>
    })
}
