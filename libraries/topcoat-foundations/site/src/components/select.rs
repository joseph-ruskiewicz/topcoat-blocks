use topcoat::{
    Result,
    context::Cx,
    icon::{IconData, icon, iconify::iconify_icon},
    view::{Attributes, Child, StaticClass, View, attributes, class, component, view},
};

/// Classes for the select control, with space for a custom dropdown arrow.
const SELECT: StaticClass = class!(
    "h-9 w-full appearance-none items-center rounded-lg border border-border",
    "bg-transparent pe-8 ps-3 text-start text-sm motion-safe:transition-colors outline-hidden",
    "focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/15",
    "aria-invalid:border-destructive aria-invalid:focus-visible:border-destructive aria-invalid:focus-visible:ring-destructive/15",
    "disabled:pointer-events-none",
);

/// Classes for browsers that support customizable select pickers. Other browsers use
/// their native picker.
const PICKER: StaticClass = class!(
    "[&::picker(select)]:[appearance:base-select]",
    "[&::picker(select)]:mt-1 [&::picker(select)]:rounded-lg",
    "[&::picker(select)]:border [&::picker(select)]:border-border",
    "[&::picker(select)]:bg-popover [&::picker(select)]:p-1",
    "[&::picker(select)]:text-popover-foreground [&::picker(select)]:shadow-sm",
    "[&::picker-icon]:hidden",
    "[&_optgroup>legend]:px-2 [&_optgroup>legend]:py-1.5",
    "[&_optgroup>legend]:text-xs [&_optgroup>legend]:font-medium",
    "[&_optgroup>legend]:text-muted-foreground [&_optgroup>legend]:cursor-default",
    "[&_optgroup>legend]:select-none",
    "[&_option]:flex [&_option]:items-center [&_option]:gap-2 [&_option]:rounded-md",
    "[&_option]:px-2 [&_option]:py-1.5 [&_option]:text-sm [&_option]:outline-none",
    "[&_option:hover]:bg-foreground/5 [&_option:focus]:bg-foreground/5",
    "[&_option:checked]:font-medium",
    "[&_option::checkmark]:order-1 [&_option::checkmark]:ml-auto",
    "[&_option::checkmark]:size-4 [&_option::checkmark]:shrink-0",
    "[&_option::checkmark]:content-[''] [&_option::checkmark]:bg-muted-foreground",
    "[&_option::checkmark]:[mask-size:100%_100%]",
    "[&_option::checkmark]:[mask-image:var(--select-checkmark)]",
);

/// The icon marking the picker's checked option.
const CHECKMARK: IconData = iconify_icon!("lucide:check");

/// Supplies the checkmark icon as a data URI in `--select-checkmark` so CSS can use it
/// as a mask.
fn checkmark_style(cx: &Cx) -> String {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{}">{}</svg>"#,
        CHECKMARK.view_box(),
        CHECKMARK.into_body().render(cx),
    );
    let mut style = String::from(r#"--select-checkmark: url("data:image/svg+xml,"#);
    // Percent-encode the characters that cannot appear in a double-quoted
    // CSS url().
    for char in svg.chars() {
        match char {
            '%' => style.push_str("%25"),
            '"' => style.push_str("%22"),
            '#' => style.push_str("%23"),
            _ => style.push(char),
        }
    }
    style.push_str(r#"")"#);
    style
}

/// Choose a value with a custom listbox or a styled native select.
///
/// Pass `<option>` or `<optgroup>` elements as children. Classes in `attrs` apply to
/// the wrapper, while other attributes and event handlers go on the `<select>`. The
/// control fills its container by default. Set `aria-invalid="true"` to show the error
/// border and focus ring.
///
/// Browsers with customizable select support also style the picker. For a styled group
/// heading, place a `<legend>` first inside an `<optgroup>` and keep its `label`
/// attribute for browsers that use the native picker.
///
/// ```ignore
/// view! {
///     select(
///         attrs: attributes! { name="region" },
///         <option>"eu-central-1"</option>
///         <option>"us-east-1"</option>
///     )
/// }
/// ```
#[component]
pub async fn select(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    // `appearance: base-select` opts into the customizable picker. It is set
    // from the wrapper because the descendant selector outranks the
    // `appearance-none` fallback in specificity, making the outcome
    // independent of stylesheet order; browsers without support drop the
    // invalid declaration and keep the fallback.
    Ok(view! {
        <span
            class=(class!(
                "relative block has-[:disabled]:opacity-50",
                "[&>select]:[appearance:base-select]",
                "[&:has(select:open)>svg]:rotate-180",
                attrs.remove("class"),
            ))
            style=(checkmark_style(cx))
        >
            <select class=(class!(SELECT, PICKER)) (attrs)>(child)</select>
            icon(
                data: iconify_icon!("lucide:chevron-down"),
                attrs: attributes! {
                    class="pointer-events-none absolute top-1/2 end-3 size-4 \
                        -translate-y-1/2 text-muted-foreground motion-safe:transition-transform"
                }
            )
        </span>
    })
}

/// A button-triggered listbox with rich options. Use select for a native picker.
#[component]
pub async fn custom_select(
    cx: &Cx,
    label: &str,
    #[default("Choose an option")] placeholder: &str,
    #[default] name: &str,
    #[default] selected: &str,
    #[default] disabled: bool,
    #[default] required: bool,
    #[default] clearable: bool,
    #[default] invalid: bool,
    #[default] align_item: bool,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div class=(class!("tf-picker tf-select", attrs.remove("class")))
            data-align-item=(align_item.to_string()) (attrs)>
            <div data-control="">
                <button type="button" role="combobox" aria-haspopup="listbox"
                    aria-expanded="false" aria-label=(label) aria-invalid=(invalid.to_string())
                    aria-required=(required.to_string()) disabled=(disabled)>
                    <span data-value="" data-placeholder=(placeholder)>(placeholder)</span>
                    icon(data: iconify_icon!("lucide:chevron-down"))
                </button>
                if clearable {
                    <button type="button" data-clear="" aria-label="Clear selection" hidden=(true) disabled=(disabled)>"×"</button>
                }
            </div>
            <div popover="manual" role="listbox" aria-label=(label)>(child)</div>
            <select aria-hidden="true" data-form="" name=((!name.is_empty()).then_some(name)) data-selected=(selected)
                aria-label=(label) tabindex="-1" required=(required) disabled=(disabled)></select>
        </div>
    })
}

/// Place a custom prefix or a complete trigger layout inside custom_select.
/// A span with data-value receives the chosen label.
#[component]
pub async fn select_trigger(cx: &Cx, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! { <span data-trigger="" hidden=(true)>(child)</span> })
}

/// A named group of options for custom_select or combobox.
#[component]
pub async fn select_group(cx: &Cx, label: &str, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <div role="group" aria-label=(label)>
            <div data-heading="">(label)</div>
            (child)
        </div>
    })
}

/// Supply a stable nonempty form value and a plain label for filtering.
/// Optional children replace the displayed row with custom markup.
#[component]
pub async fn select_option(
    cx: &Cx,
    value: &str,
    label: &str,
    #[default] disabled: bool,
    #[default] selected: bool,
    #[default] keywords: &str,
    #[default] attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div role="option" data-value=(value) data-label=(label) data-keywords=(keywords)
            aria-disabled=(disabled.to_string()) aria-selected=(selected.to_string()) (attrs)>
            (child)
        </div>
    })
}
