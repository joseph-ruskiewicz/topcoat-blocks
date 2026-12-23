use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    view::{Attributes, StaticClass, View, class, component, view},
};

/// Classes for the input's dimensions, border, and interaction states.
const INPUT: StaticClass = class!(
    "h-9 w-full min-w-0 rounded-lg border border-border bg-transparent px-3",
    "text-sm motion-safe:transition-colors outline-hidden",
    "placeholder:text-muted-foreground",
    "file:me-3 file:h-full file:border-0 file:bg-transparent file:text-sm file:font-medium",
    "focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/15",
    "aria-invalid:border-destructive aria-invalid:focus-visible:border-destructive aria-invalid:focus-visible:ring-destructive/15",
    "disabled:pointer-events-none disabled:opacity-50",
);

// The button always controls its adjacent input, including in repeated forms.
const ACTION: StaticClass = class!(
    "group grid w-8 cursor-pointer place-items-center rounded-md text-lg text-muted-foreground",
    "hover:bg-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-ring",
    "disabled:cursor-not-allowed disabled:opacity-50",
);

const COPY_VALUE: &str = r#"
    const input = this.parentElement.previousElementSibling;
    if (input.disabled) return;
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
    const input = this.parentElement.previousElementSibling;
    const show = input.type === 'password';
    input.type = show ? 'text' : 'password';
    this.toggleAttribute('data-revealed', show);
    this.setAttribute('aria-label', show ? 'Hide password' : 'Show password');
"#;

/// A styled input.
///
/// Pass input attributes and event handlers through `attrs`. Extra classes are added to
/// the input's classes. It fills its container by default. Set `aria-invalid="true"` to
/// show the error border and focus ring.
///
/// Set `copy_button: true` to copy the current value from an editable or read-only
/// field. Clipboard access requires HTTPS or localhost.
///
/// Set `password_toggle: true` to set the type to password and include an eye
/// button. This overrides any type in `attrs`. The button uses an inline click
/// handler. Leave both options off for a plain input.
///
/// ```ignore
/// view! {
///     input(attrs: attributes! { type="email" placeholder="you@example.com" })
/// }
/// ```
#[component]
pub async fn input(
    cx: &Cx,
    #[default] password_toggle: bool,
    #[default] copy_button: bool,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    let extra = attrs.remove("class");
    if password_toggle {
        attrs.insert(cx, "type", "password");
    }
    Ok(view! {
        if password_toggle || copy_button {
            let id = attrs.get("id").cloned();
            let disabled = attrs.get("disabled").cloned();
            let padding = if password_toggle && copy_button { "pe-18" } else { "pe-10" };
            <span data-input-actions="true" class="relative block w-full min-w-0">
                <input class=(class!(INPUT, padding, extra)) (attrs)>
                <span class="absolute inset-y-0.5 end-0.5 flex">
                    if password_toggle {
                        <button
                            type="button" aria-label="Show password"
                            aria-controls=(id.clone()) disabled=(disabled.clone())
                            onclick=(TOGGLE_PASSWORD) class=(ACTION)
                        >
                            <span aria-hidden="true" class="group-data-revealed:hidden">
                                icon(data: iconify_icon!("lucide:eye"))
                            </span>
                            <span aria-hidden="true" class="hidden group-data-revealed:block">
                                icon(data: iconify_icon!("lucide:eye-off"))
                            </span>
                        </button>
                    }
                    if copy_button {
                        <button
                            type="button" aria-label="Copy value" title="Copy value"
                            aria-controls=(id) disabled=(disabled)
                            onclick=(COPY_VALUE) class=(ACTION)
                        >
                            <span aria-hidden="true" class="group-data-copied:hidden">
                                icon(data: iconify_icon!("lucide:copy"))
                            </span>
                            <span aria-hidden="true" class="hidden group-data-copied:block">
                                icon(data: iconify_icon!("lucide:check"))
                            </span>
                        </button>
                    }
                </span>
            </span>
        } else {
            <input class=(class!(INPUT, extra)) (attrs)>
        }
    })
}
