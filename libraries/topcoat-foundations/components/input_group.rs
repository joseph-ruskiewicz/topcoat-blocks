use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    view::{Attributes, Child, View, attributes, class, component, view},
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
/// Put the control first for keyboard navigation. Set `disabled: true` on the group
/// to disable all native controls, including buttons in addons.
#[component]
pub async fn input_group(
    cx: &Cx,
    label: &str,
    #[default] disabled: bool,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    if disabled {
        attrs.insert(cx, "disabled", true);
    }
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
            onclick="if (!event.defaultPrevented && !event.target.closest('button,a,input,select,textarea,label,summary,[role=button],[tabindex],[contenteditable]')) this.parentElement.querySelector(':scope > input,:scope > textarea,:scope > [data-group-control] :is(input:not([type=hidden]),textarea,select,[contenteditable=true],[tabindex])')?.focus()"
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

const COPY_VALUE: &str = r#"
    const input = this.closest('.tf-input_group').querySelector(
        ':scope > input:not([type=hidden]), :scope > textarea, :scope > [data-group-control] :is(input:not([type=hidden]),textarea)'
    );
    if (!input || input.matches(":disabled")) return;
    const value = input.value;
    this.resetCopy?.();
    const reset = () => {
        clearTimeout(this.copyTimer);
        delete this.resetCopy;
        this.removeAttribute('data-copied');
        this.setAttribute('aria-label', 'Copy value');
        this.title = 'Copy value';
        input.removeEventListener('input', reset);
    };
    const feedback = copied => {
        if (input.value !== value) return;
        this.resetCopy = reset;
        this.toggleAttribute('data-copied', copied);
        this.title = copied ? 'Copied' : 'Copy failed';
        this.setAttribute('aria-label', this.title);
        input.addEventListener('input', reset, { once: true });
        this.copyTimer = setTimeout(reset, 2000);
    };
    if (navigator.clipboard) {
        navigator.clipboard.writeText(value).then(() => feedback(true), () => feedback(false));
    } else {
        feedback(false);
    }
"#;

const TOGGLE_PASSWORD: &str = r#"
    const input = this.closest('.tf-input_group').querySelector(
        ':scope > input:not([type=hidden]), :scope > textarea, :scope > [data-group-control] :is(input:not([type=hidden]),textarea)'
    );
    if (!input || input.matches(':disabled')) return;
    if (input.type !== 'password' && !this.hasAttribute('data-revealed')) return;
    const show = input.type === 'password';
    input.type = show ? 'text' : 'password';
    this.toggleAttribute('data-revealed', show);
    this.setAttribute('aria-label', show ? 'Hide password' : 'Show password');
"#;

/// Show or hide the password input in this group. Start with type="password".
#[component]
pub async fn input_group_password_toggle(
    cx: &Cx,
    #[default] attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        input_group_button(
            size: InputGroupButtonSize::IconSm,
            attrs: attributes! {
                aria-label="Show password" onclick=(TOGGLE_PASSWORD)
                (attrs)
            },
            <span aria-hidden="true" data-action-icon="default">
                icon(data: iconify_icon!("lucide:eye"))
            </span>
            <span aria-hidden="true" data-action-icon="active">
                icon(data: iconify_icon!("lucide:eye-off"))
            </span>
        )
    })
}

/// Copy the current input or textarea value. Requires HTTPS or localhost.
#[component]
pub async fn input_group_copy_button(
    cx: &Cx,
    #[default] attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        input_group_button(
            size: InputGroupButtonSize::IconSm,
            attrs: attributes! {
                aria-label="Copy value" onclick=(COPY_VALUE)
                (attrs)
            },
            <span aria-hidden="true" data-action-icon="default">
                icon(data: iconify_icon!("lucide:copy"))
            </span>
            <span aria-hidden="true" data-action-icon="active">
                icon(data: iconify_icon!("lucide:check"))
            </span>
        )
    })
}
