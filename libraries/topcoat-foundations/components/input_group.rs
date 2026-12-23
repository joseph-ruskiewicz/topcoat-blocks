use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};

/// Position an addon relative to the direction of the control.
#[derive(Clone, Copy, Default)]
pub enum InputGroupAlign {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

/// Combine an input or textarea with text, icons or actions inside one border.
/// Put the control first for keyboard navigation. Set disabled on the group
/// to disable all native controls, including buttons in addons.
#[component]
pub async fn input_group(
    cx: &Cx,
    label: &str,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <fieldset
            class=(class!("tf-input_group", attrs.remove("class")))
            aria-label=(label)
            (attrs)
        >
            (child)
        </fieldset>
    })
}

/// Add content at the inline start (default), inline end, top or bottom.
/// Clicking passive content focuses the input. Interactive children keep their actions.
#[component]
pub async fn input_group_addon(
    cx: &Cx,
    #[default] align: InputGroupAlign,
    #[default] child: Child<'_>,
    #[default] attrs: Attributes,
) -> Result<impl View> {
    let position = match align {
        InputGroupAlign::InlineStart => "inline-start",
        InputGroupAlign::InlineEnd => "inline-end",
        InputGroupAlign::BlockStart => "block-start",
        InputGroupAlign::BlockEnd => "block-end",
    };
    Ok(view! {
        <div
            data-align=(position)
            onclick="if (!event.defaultPrevented && !event.target.closest('button,a,input,select,textarea,label,summary,[role=button],[tabindex],[contenteditable]')) this.parentElement.querySelector(':scope > input,:scope > textarea,:scope > [data-input-actions] > input,:scope > [data-group-control] :is(input:not([type=hidden]),textarea,select,[contenteditable=true],[tabindex])')?.focus()"
            (attrs)
        >
            (child)
        </div>
    })
}

/// Wrap a custom control so it fills the remaining space and receives addon clicks.
/// Place the editable element before any secondary controls.
#[component]
pub async fn input_group_control(
    cx: &Cx,
    #[default] child: Child<'_>,
    #[default] attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div data-group-control="" (attrs)>(child)</div>
    })
}

/// A non-editable prefix or suffix inside an addon.
#[component]
pub async fn input_group_text(
    cx: &Cx,
    #[default] child: Child<'_>,
    #[default] attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <span data-group-text="" (attrs)>(child)</span>
    })
}

/// Choose a compact text or square icon button.
#[derive(Clone, Copy, Default)]
pub enum InputGroupButtonSize {
    Xs,
    #[default]
    Sm,
    IconXs,
    IconSm,
}

/// An addon action. Defaults to type="button" so it won't submit a surrounding form.
/// Give icon-only actions an accessible name with aria-label.
#[component]
pub async fn input_group_button(
    cx: &Cx,
    #[default] size: InputGroupButtonSize,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    if attrs.get("type").is_none() {
        attrs.insert(cx, "type", "button");
    }
    let size = match size {
        InputGroupButtonSize::Xs => "xs",
        InputGroupButtonSize::Sm => "sm",
        InputGroupButtonSize::IconXs => "icon-xs",
        InputGroupButtonSize::IconSm => "icon-sm",
    };
    Ok(view! {
        <button data-group-button=(size) (attrs)>(child)</button>
    })
}
