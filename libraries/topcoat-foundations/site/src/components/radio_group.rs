use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, StaticClass, View, class, component, view},
};

/// Layout of the radio items.
#[derive(Clone, Copy, Default)]
#[allow(dead_code)]
pub enum RadioGroupOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// A group of options that allows one selection.
/// The shared Foundations script applies name, default_value and required to
/// the radios. Explicit native item attributes still work without the script.
#[component]
pub async fn radio_group(
    cx: &Cx,
    #[default] invalid: bool,
    #[default] name: &str,
    #[default] label: &str,
    #[default] default_value: &str,
    #[default] orientation: RadioGroupOrientation,
    #[default(3)] spacing: u8,
    #[default] required: bool,
    #[default] disabled: bool,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    if invalid {
        attrs.insert(cx, "aria-invalid", "true");
    }
    let layout = match orientation {
        RadioGroupOrientation::Vertical => class!("grid"),
        RadioGroupOrientation::Horizontal => class!("flex flex-wrap items-center"),
    };
    if !label.is_empty() {
        attrs.insert(cx, "aria-label", label.to_owned());
    }
    Ok(view! {
        <fieldset
            role="radiogroup"
            disabled=(disabled)
            data-radio-name=(name)
            data-radio-default=(default_value)
            data-required=(required.to_string())
            style=(format!("gap:{}rem", f32::from(spacing) / 4.0))
            class=(class!("tf-radio_group min-w-0 border-0 p-0 m-0", layout, attrs.remove("class")))
            (attrs)
        >
            (child)
        </fieldset>
    })
}

/// Classes for the radio input and its selected border.
const RADIO: StaticClass = class!(
    "peer size-4 shrink-0 appearance-none rounded-full border border-border",
    "bg-background motion-safe:transition-colors outline-hidden checked:border-primary",
    "focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/15",
    "disabled:pointer-events-none aria-invalid:border-destructive aria-invalid:focus-visible:ring-destructive/25",
);

/// The classes for the dot marking the picked option.
const DOT: StaticClass = class!(
    "pointer-events-none absolute inset-0 m-auto size-2 rounded-full bg-primary",
    "opacity-0 motion-safe:transition-opacity peer-checked:opacity-100",
);

/// A native radio input styled as a group option.
///
/// Pair it with a label. Classes in `attrs` apply to the wrapper, while other
/// attributes go on the `<input>`.
#[component]
pub async fn radio_group_item(
    cx: &Cx,
    #[default] checked: bool,
    #[default] disabled: bool,
    #[default] invalid: bool,
    #[default] value: &str,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    if checked {
        attrs.insert(cx, "checked", true);
    }
    if disabled {
        attrs.insert(cx, "disabled", true);
    }
    if invalid {
        attrs.insert(cx, "aria-invalid", "true");
    }
    if !value.is_empty() {
        attrs.insert(cx, "value", value.to_owned());
    }
    let control = view! {
        <span class=(class!(
            "peer relative inline-flex shrink-0 has-[:disabled]:opacity-50",
            attrs.remove("class"),
        ))>
            <input type="radio" class=(RADIO) (attrs)>
            <span class=(DOT)></span>
        </span>
    };
    Ok(view! {
        if value.is_empty() {
            (control)
        } else {
            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:opacity-60">
                (control)
                <span>(child)</span>
            </label>
        }
    })
}
