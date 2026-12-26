// The component macro references its own deprecated layout props.
#![allow(deprecated)]

use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, PromotedStr, StaticClass, View, class, component, view},
};

/// How a [`toggle`] relates to the others sharing its `name`.
///
/// [`Default`] is `ToggleKind::Independent`, used when no kind is given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ToggleKind {
    /// A toggle that presses and unpresses on its own, like a checkbox.
    #[default]
    Independent,
    /// A radio-style toggle. Only one toggle with the same name can be selected.
    Exclusive,
}

impl ToggleKind {
    /// The native input type that manages this toggle's selection behavior.
    fn input_type(self) -> PromotedStr {
        match self {
            Self::Independent => PromotedStr(&"checkbox"),
            Self::Exclusive => PromotedStr(&"radio"),
        }
    }
}

/// Border treatment for a toggle or group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

/// The size of a [`toggle`].
///
/// [`Default`] is `ToggleSize::Md`, used when no size is given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ToggleSize {
    /// A compact toggle.
    Sm,
    /// The standard toggle size.
    #[default]
    Md,
    /// A prominent toggle.
    Lg,
}

impl ToggleSize {
    /// Classes for the toggle dimensions.
    fn classes(self) -> StaticClass {
        match self {
            Self::Sm => class!("h-8 gap-1.5 rounded-md px-2"),
            Self::Md => class!("h-9 gap-2 rounded-lg px-3"),
            Self::Lg => class!("h-10 gap-2 rounded-lg px-4"),
        }
    }
}

/// Classes that style the label from its input's checked, focused, and disabled states.
const BASE: StaticClass = class!(
    "inline-flex shrink-0 cursor-pointer items-center justify-center border",
    "text-sm font-medium whitespace-nowrap motion-safe:transition-colors select-none",
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground",
    "has-[:checked]:bg-primary has-[:checked]:text-primary-foreground",
    "has-[:focus-visible]:border-ring has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-ring/15",
    "has-[:disabled]:pointer-events-none has-[:disabled]:opacity-50",
);

/// A control that stays pressed when selected.
///
/// The native input manages selection without JavaScript and submits its value with the
/// surrounding form. Use `kind` to choose independent or exclusive selection. Exclusive
/// toggles form a group through a shared `name` attribute.
///
/// Pass the label as children and input attributes through `attrs`. Classes apply to
/// the wrapping label, while other attributes go on the `<input>`.
///
/// ```ignore
/// view! {
///     toggle(
///         name: "bold", checked: true,
///         icon(data: iconify_icon!("lucide:bold"), label: "Bold")
///     )
/// }
/// ```
#[component]
pub async fn toggle(
    cx: &Cx,
    /// Whether the toggle presses on its own or as one of a group.
    #[default]
    kind: ToggleKind,
    #[default] variant: ToggleVariant,
    /// The dimensions of the toggle.
    #[default]
    size: ToggleSize,
    #[into]
    #[default]
    name: String,
    #[into]
    #[default]
    value: String,
    #[default] checked: bool,
    #[default] disabled: bool,
    /// Extra attributes for the `<input>` element.
    #[default]
    mut attrs: Attributes,
    /// The toggle's content.
    #[default]
    child: Child<'_>,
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
    // The input is taken out of the layout rather than hidden outright: a
    // `display: none` control is neither focusable nor announced, while an
    // `sr-only` one still takes keyboard focus and reads as the checkbox or
    // radio button it is, named by the label around it.
    let border = match variant {
        ToggleVariant::Default => class!("border-transparent"),
        ToggleVariant::Outline => class!("border-border"),
    };
    Ok(view! {
        <label class=(class!(BASE, border, size.classes(), attrs.remove("class")))>
            <input type=(kind.input_type()) class="peer sr-only" (attrs)>
            (child)
        </label>
    })
}

/// Legacy layout helper. Use the toggle_group module for managed selection.
///
/// This component only arranges the controls. Give exclusive toggles the same `name`
/// attribute to make them a selection group.
///
/// ```ignore
/// view! {
///     toggle_group(
///         for (value, text) in [("day", "Day"), ("week", "Week")] {
///             toggle(
///                 kind: ToggleKind::Exclusive,
///                 size: ToggleSize::Sm,
///                 attrs: attributes! { name="range" value=(value) },
///                 (text)
///             )
///         }
///     )
/// }
/// ```
#[deprecated(note = "Use the toggle_group module for managed selection")]
#[component]
pub async fn toggle_group(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!(
                "inline-flex w-fit items-center gap-1 rounded-lg border border-border p-1",
                attrs.remove("class"),
            ))
            (attrs)
        >
            (child)
        </div>
    })
}
