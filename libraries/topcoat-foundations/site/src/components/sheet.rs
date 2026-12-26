use topcoat::{
    Result,
    context::Cx,
    runtime::Expr,
    view::{Attributes, Child, StaticClass, View, class, component, view},
};

/// Classes for a viewport overlay with no edge padding. Set `display` only for the open
/// state so the native closed state remains hidden.
// Clipping prevents autofocus from scrolling the panel past its entrance animation.
const OVERLAY: StaticClass = class!(
    "fixed inset-0 z-50 size-full max-h-none max-w-none overflow-clip",
    "bg-black/50 text-foreground open:flex",
);

// Native light dismissal needs the dialog box to stop at the panel edge.
const PANEL: StaticClass = class!(
    "fixed inset-0 z-50 m-0 max-h-full max-w-none overflow-clip bg-transparent p-0",
    "text-foreground open:flex backdrop:bg-black/50",
    "backdrop:opacity-0 open:backdrop:opacity-100 starting:open:backdrop:opacity-0",
    "motion-safe:backdrop:[transition:opacity_200ms_ease-out,display_200ms_allow-discrete,overlay_200ms_allow-discrete]",
    "has-[>[data-sheet-side=left]]:mr-auto has-[>[data-sheet-side=right]]:ml-auto",
    "has-[>[data-sheet-side=top]]:mb-auto has-[>[data-sheet-side=bottom]]:mt-auto",
    "has-[>[data-sheet-side=left]]:h-full has-[>[data-sheet-side=right]]:h-full",
    "has-[>[data-sheet-side=left]]:w-[min(24rem,100%-3rem)] has-[>[data-sheet-side=right]]:w-[min(24rem,100%-3rem)]",
    "has-[>[data-sheet-side=top]]:w-full has-[>[data-sheet-side=bottom]]:w-full",
);

/// Classes that fade the overlay in and out. `allow-discrete` keeps it displayed
/// through the exit transition, and `@starting-style` supplies the entry opacity.
const FADE: StaticClass = class!(
    "opacity-0 open:opacity-100 starting:open:opacity-0",
    "motion-safe:[transition:opacity_200ms_ease-out,display_200ms_allow-discrete,overlay_200ms_allow-discrete]",
);

/// A panel that slides in from an edge of the page.
///
/// Pass a boolean to `open` for a fixed state, or a runtime expression to control it in
/// the browser. Like [`dialog`](super::dialog::dialog), it needs application scripting
/// for focus trapping and Escape dismissal.
///
/// Pass a `sheet_content` panel as children and choose its edge with `side`. Use dialog
/// components to arrange its contents. `attrs` are forwarded to the `<dialog>`, with
/// extra classes added to its classes.
///
/// ```ignore
/// view! {
///     sheet(
///         open: filtering,
///         sheet_content(
///             dialog_header(
///                 dialog_title("Filters")
///                 dialog_description("Narrow the deployments below.")
///             )
///             (fields)
///         )
///     )
/// }
/// ```
#[component]
pub async fn sheet(
    cx: &Cx,
    /// Whether the sheet shows.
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
    /// The sheet's content.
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

/// The edge a [`sheet_content`] lies against.
///
/// [`Default`] is `SheetSide::Right`, used when no side is given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SheetSide {
    /// Along the left edge, full height.
    Left,
    /// Along the right edge at full height.
    #[default]
    Right,
    /// Across the top edge, full width.
    Top,
    /// Across the bottom edge, full width.
    Bottom,
}

impl SheetSide {
    /// Classes that position the panel at the selected edge.
    fn classes(self) -> StaticClass {
        match self {
            Self::Left => class!("mr-auto h-full w-full max-w-sm border-r"),
            Self::Right => class!("ml-auto h-full w-full max-w-sm border-l"),
            Self::Top => class!("mb-auto max-h-full w-full border-b"),
            Self::Bottom => class!("mt-auto max-h-full w-full border-t"),
        }
    }

    /// Classes that slide the panel in and out from the selected edge.
    fn motion(self) -> StaticClass {
        match self {
            Self::Left => class!(
                "-translate-x-full in-[[open]]:translate-x-0",
                "starting:in-[[open]]:-translate-x-full",
            ),
            Self::Right => class!(
                "translate-x-full in-[[open]]:translate-x-0",
                "starting:in-[[open]]:translate-x-full",
            ),
            Self::Top => class!(
                "-translate-y-full in-[[open]]:translate-y-0",
                "starting:in-[[open]]:-translate-y-full",
            ),
            Self::Bottom => class!(
                "translate-y-full in-[[open]]:translate-y-0",
                "starting:in-[[open]]:translate-y-full",
            ),
        }
    }
}

/// Classes for a sheet panel with vertically stacked content and internal scrolling.
const CONTENT: StaticClass = class!(
    "flex flex-col gap-4 overflow-y-auto border-border bg-card p-6",
    "text-card-foreground shadow-sm motion-safe:[transition:translate_200ms_ease-out]",
);

/// The content panel inside a sheet.
///
/// `side` chooses its edge and defaults to `Right`. `attrs` are forwarded to the
/// `<div>`, with extra classes added to its classes. Use them to adjust the panel's
/// dimensions.
#[component]
pub async fn sheet_content(
    cx: &Cx,
    /// The edge the panel lies against.
    #[default]
    side: SheetSide,
    /// Extra attributes for the `<div>` element.
    #[default]
    mut attrs: Attributes,
    /// The panel's sections.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-sheet-side=(match side {
                SheetSide::Left => "left",
                SheetSide::Right => "right",
                SheetSide::Top => "top",
                SheetSide::Bottom => "bottom",
            })
            class=(class!(CONTENT, side.classes(), side.motion(), attrs.remove("class")))
            (attrs)
        >
            (child)
        </div>
    })
}
