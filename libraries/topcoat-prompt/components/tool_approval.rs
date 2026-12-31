use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A request to approve or reject a proposed tool call before it runs.
#[component]
pub async fn tool_approval(
    cx: &Cx,
    /// The action and its consequences.
    description: &str,
    /// The action label on the positive button.
    #[default("Approve")]
    approve_label: &str,
    /// The action label on the negative button.
    #[default("Reject")]
    reject_label: &str,
    /// Prevent repeat decisions while the application saves a response.
    #[default]
    disabled: bool,
    /// Approve button attributes. Validate permission on the server.
    #[default]
    approve_attrs: Attributes,
    /// Reject button attributes.
    #[default]
    reject_attrs: Attributes,
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            role="group"
            aria-label="Tool approval"
            data-slot="tool-approval"
            class=(class!(
                "grid w-full gap-3 rounded-lg border border-border p-4 text-sm",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <p>(description)</p>
            <div class="flex justify-end gap-2">
                <button
                    type="button"
                    value="Rejected"
                    disabled=(disabled)
                    class="rounded-lg border border-border px-3 py-1.5 hover:bg-muted"
                    (reject_attrs)
                >
                    (reject_label)
                </button>
                <button
                    type="button"
                    value="Approved"
                    disabled=(disabled)
                    class="rounded-lg bg-primary px-3 py-1.5 text-primary-foreground"
                    (approve_attrs)
                >
                    (approve_label)
                </button>
            </div>
        </div>
    })
}
