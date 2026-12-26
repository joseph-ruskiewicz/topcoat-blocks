use topcoat::{
    Result,
    context::Cx,
    runtime::Expr,
    view::{Attributes, Child, StaticClass, View, class, component, view},
};

/// Classes for the overlay that covers the viewport.
///
/// Set `display` only for the open state so the native closed state remains hidden.
const OVERLAY: StaticClass = class!(
    "fixed inset-0 z-50 size-full max-h-none max-w-none items-start",
    "justify-center overflow-y-auto bg-black/50 p-4 text-foreground",
    "open:flex",
);

// Native light dismissal needs the dialog box to stop at the panel edge.
const PANEL: StaticClass = class!(
    "fixed inset-0 z-50 m-auto w-[calc(100%-2rem)] max-w-lg max-h-[calc(100%-2rem)]",
    "overflow-y-auto rounded-xl bg-transparent p-0 text-foreground backdrop:bg-black/50",
    "backdrop:opacity-0 open:backdrop:opacity-100 starting:open:backdrop:opacity-0",
    "motion-safe:backdrop:[transition:opacity_200ms_ease-out,display_200ms_allow-discrete,overlay_200ms_allow-discrete]",
);

/// Classes that fade the overlay in and out.
///
/// `allow-discrete` keeps it displayed through the exit transition. `@starting-style`
/// supplies the entry transition's initial opacity.
const FADE: StaticClass = class!(
    "opacity-0 open:opacity-100 starting:open:opacity-0",
    "motion-safe:[transition:opacity_200ms_ease-out,display_200ms_allow-discrete,overlay_200ms_allow-discrete]",
);

/// A panel displayed over the page.
///
/// Pass a boolean to `open` for a fixed state, or a runtime expression to control it in
/// the browser. The overlay blocks clicks on the page behind it. Focus trapping and
/// Escape dismissal require application scripting.
///
/// Pass a `dialog_content` panel as child content. `attrs` are forwarded to the
/// `<dialog>`, with extra classes added to its classes.
/// Give the dialog an accessible name with `aria-label`, or use `aria-labelledby`
/// to reference its title's ID.
///
/// ```ignore
/// view! {
///     dialog(
///         open: confirming,
///         dialog_content(
///             dialog_header(
///                 dialog_title("Delete workspace")
///                 dialog_description("This cannot be undone.")
///             )
///             dialog_footer(
///                 // Closing the dialog is navigating to a page that
///                 // renders it closed.
///                 <a
///                     href="/workspace"
///                     class=(button_variants(ButtonVariant::Ghost, ButtonSize::Md))
///                 >
///                     "Cancel"
///                 </a>
///                 button(variant: ButtonVariant::Destructive, "Delete")
///             )
///         )
///     )
/// }
/// ```
#[component]
pub async fn dialog(
    cx: &Cx,
    /// Whether the dialog shows.
    #[into]
    open: Expr<bool>,
    /// Allow an outside click or tap to dismiss the modal. Defaults to false.
    /// Use showModal() to open it and the close event to sync controlled state.
    #[default]
    close_on_backdrop: bool,
    #[into]
    #[default]
    label: String,
    /// Extra attributes for the `<dialog>` element.
    #[default]
    mut attrs: Attributes,
    /// The dialog's content.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    if !label.is_empty() {
        attrs.insert(cx, "aria-label", label);
    }
    let layout = if close_on_backdrop { PANEL } else { OVERLAY };
    Ok(view! {
        <dialog
            :open=(open)
            closedby=(close_on_backdrop.then_some("any"))
            class=(class!(layout, FADE, attrs.remove("class")))
            (attrs)
        >
            (child)
        </dialog>
    })
}

/// Classes for the dialog panel. Automatic vertical margins center short panels while
/// keeping the top of an oversized panel reachable by scrolling.
const CONTENT: StaticClass = class!(
    "relative my-auto flex w-full max-w-lg flex-col gap-4 rounded-xl",
    "border border-border bg-card p-6 text-card-foreground shadow-sm",
);

/// Classes that scale and fade the panel as the dialog opens or closes.
const MOTION: StaticClass = class!(
    "scale-95 opacity-0 in-[[open]]:scale-100 in-[[open]]:opacity-100",
    "starting:in-[[open]]:scale-95 starting:in-[[open]]:opacity-0",
    "motion-safe:[transition:scale_200ms_ease-out,opacity_200ms_ease-out]",
);

/// The content panel inside a dialog.
///
/// Pass the dialog's sections as children. To override its maximum width, use a more
/// specific class such as `[&]:max-w-xl` in `attrs`, or edit the component's classes.
#[component]
pub async fn dialog_content(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div class=(class!(CONTENT, MOTION, attrs.remove("class"))) (attrs)>
            (child)
        </div>
    })
}

/// The opening section of a [`dialog_content`], stacking a [`dialog_title`]
/// and an optional [`dialog_description`].
#[component]
pub async fn dialog_header(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div class=(class!("flex flex-col gap-1.5", attrs.remove("class"))) (attrs)>
            (child)
        </div>
    })
}

/// The heading of a [`dialog`], rendered as an `<h2>`.
#[component]
pub async fn dialog_title(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <h2
            class=(class!("text-lg leading-none font-semibold", attrs.remove("class")))
            (attrs)
        >
            (child)
        </h2>
    })
}

/// Text that explains the dialog's purpose or requested action.
#[component]
pub async fn dialog_description(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <p
            class=(class!("text-sm text-muted-foreground", attrs.remove("class")))
            (attrs)
        >
            (child)
        </p>
    })
}

/// A row of actions aligned to the right of the dialog. Actions wrap when they do not
/// fit.
#[component]
pub async fn dialog_footer(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!(
                "flex flex-wrap items-center justify-end gap-2",
                attrs.remove("class"),
            ))
            (attrs)
        >
            (child)
        </div>
    })
}
