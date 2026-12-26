use topcoat::{
    Result,
    context::Cx,
    runtime::Expr,
    view::{Attributes, Child, View, attributes, component, view},
};

use super::dialog::dialog;

/// A dialog that asks the user to respond to an important message.
///
/// Build its content with the dialog components and provide actions for answering or
/// cancelling. It uses `role="alertdialog"` and has the same focus and dismissal
/// requirements as [`dialog`].
///
/// Pass `aria-labelledby` and `aria-describedby` in `attrs`, pointing to the title and
/// description IDs. Other attributes are forwarded to the `<dialog>`.
///
/// ```ignore
/// view! {
///     alert_dialog(
///         open: confirming,
///         dialog_content(
///             dialog_header(
///                 dialog_title("Delete this workspace?")
///                 dialog_description("Its projects and deploys go with it.")
///             )
///             dialog_footer(
///                 <a href="/workspace" class=(button_variants(
///                     ButtonVariant::Ghost,
///                     ButtonSize::Md,
///                 ))>"Keep it"</a>
///                 button(variant: ButtonVariant::Destructive, "Delete")
///             )
///         )
///     )
/// }
/// ```
#[component]
pub async fn alert_dialog(
    cx: &Cx,
    /// Whether the alert dialog shows.
    #[into]
    open: Expr<bool>,
    /// Allow an outside click or tap to dismiss the modal. Defaults to false.
    /// Use showModal() to open it and the close event to sync controlled state.
    #[default]
    close_on_backdrop: bool,
    /// Use a narrower panel with less padding.
    #[default]
    compact: bool,
    #[into]
    #[default]
    label: String,
    #[default] mut attrs: Attributes,
    /// The alert dialog's content.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    if !label.is_empty() {
        attrs.insert(cx, "aria-label", label);
    }
    let classes = topcoat::view::class!(
        "data-[compact=true]:[&>div]:max-w-xs! data-[compact=true]:[&[closedby=any]]:max-w-xs! data-[compact=true]:[&>div]:p-4!",
        attrs.remove("class")
    );
    Ok(view! {
        dialog(
            open: open,
            close_on_backdrop: close_on_backdrop,
            attrs: attributes! { role="alertdialog" class=(classes) data-compact=(compact.to_string()) (attrs) },
            (child)
        )
    })
}

#[component]
pub async fn alert_dialog_media(cx: &Cx, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(
        view! { <div class="mx-auto mb-3 grid size-12 place-items-center rounded-full bg-muted" aria-hidden="true">(child)</div> },
    )
}

/// Native dialog actions. Cancel gets initial focus and never submits a destructive value.
#[component]
pub async fn alert_dialog_actions(
    cx: &Cx,
    confirm: &str,
    #[default("Cancel")] cancel: &str,
    #[default] destructive: bool,
) -> Result<impl View> {
    let style = if destructive {
        "rounded-md bg-red-700 px-3 py-2 text-white"
    } else {
        "rounded-md bg-primary px-3 py-2 text-primary-foreground"
    };
    Ok(view! {
        <form method="dialog" class="mt-4 flex flex-wrap justify-end gap-2 text-sm">
            <button autofocus=(true) class="rounded-md border px-3 py-2" value="cancel">(cancel)</button>
            <button class=(style) value="confirm">(confirm)</button>
        </form>
    })
}
