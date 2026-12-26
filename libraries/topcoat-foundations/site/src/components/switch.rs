use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, StaticClass, View, class, component, view},
};

/// Classes for the checkbox input that forms the switch track.
const SWITCH: StaticClass = class!(
    "peer border border-transparent aria-invalid:border-destructive aria-invalid:focus-visible:ring-destructive/25 shrink-0 appearance-none rounded-full",
    "bg-foreground/20 shadow-xs motion-safe:transition-colors outline-hidden checked:bg-primary",
    "focus-visible:inset-ring-1 focus-visible:inset-ring-ring focus-visible:ring-2 focus-visible:ring-ring/15",
    "checked:focus-visible:inset-ring-1 checked:focus-visible:inset-ring-primary-foreground",
    "disabled:pointer-events-none",
);

/// Classes that position the thumb at either end of the track according to the checked
/// state.
const THUMB: StaticClass = class!(
    "pointer-events-none absolute top-1/2 start-0.5 -translate-y-1/2",
    "rounded-full bg-background shadow-xs motion-safe:transition-transform",
);

/// Track and thumb dimensions.
#[derive(Clone, Copy, Default)]
#[allow(dead_code)]
pub enum SwitchSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// An on/off control for a setting.
///
/// Uses a native checkbox with the `switch` role. Pass `checked: true` for the
/// initial state. Classes apply to the wrapper, while other attributes and event
/// handlers go on the `<input>`.
///
/// ```ignore
/// view! {
///     <div class="flex items-center gap-2">
///         let airplane_mode = element_id(cx);
///         switch(checked: true, attrs: attributes! { id=(&airplane_mode) })
///         label(attrs: attributes! { for=(&airplane_mode) }, "Airplane mode")
///     </div>
/// }
/// ```
#[component]
pub async fn switch(
    cx: &Cx,
    #[into]
    #[default]
    name: String,
    #[into]
    #[default]
    value: String,
    #[default] checked: bool,
    #[default] disabled: bool,
    #[default] required: bool,
    #[default] invalid: bool,
    #[default] size: SwitchSize,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    if !name.is_empty() {
        attrs.insert(cx, "name", name);
    }
    if !value.is_empty() {
        attrs.insert(cx, "value", value);
    }
    if checked {
        attrs.insert(cx, "checked", true);
    }
    if disabled {
        attrs.insert(cx, "disabled", true);
    }
    if required {
        attrs.insert(cx, "required", true);
    }
    if invalid {
        attrs.insert(cx, "aria-invalid", "true");
    }
    // The thumb cannot be drawn by the `<input>` itself, which renders no
    // children or pseudo-elements: it is a sibling overlaid on the track,
    // slid to the far end by the input's `peer` state while checked.
    let (track, thumb) = match size {
        SwitchSize::Sm => (class!("h-4 w-7"), class!("size-3 peer-checked:translate-x-3 rtl:peer-checked:-translate-x-3")),
        SwitchSize::Md => (class!("h-4.5 w-8"), class!("size-3.5 peer-checked:translate-x-3.5 rtl:peer-checked:-translate-x-3.5")),
        SwitchSize::Lg => (class!("h-6 w-11"), class!("size-5 peer-checked:translate-x-5 rtl:peer-checked:-translate-x-5")),
    };
    Ok(view! {
        <span
            class=(class!(
                "peer relative inline-flex shrink-0 has-[:disabled]:opacity-50",
                attrs.remove("class"),
            ))
        >
            <input type="checkbox" role="switch" class=(class!(SWITCH, track)) (attrs)>
            <span class=(class!(THUMB, thumb))></span>
        </span>
    })
}
