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
            onclick="if (!event.defaultPrevented && !event.target.closest('button,a,input,select,textarea,label,summary,[role=button],[tabindex],[contenteditable]')) this.parentElement.querySelector(':scope > input,:scope > textarea,:scope > [data-input-actions] > input')?.focus()"
            (attrs)
        >
            (child)
        </div>
    })
}
