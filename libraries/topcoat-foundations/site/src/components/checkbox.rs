use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    view::{Attributes, StaticClass, View, attributes, class, component, view},
};

/// Classes for the native checkbox input and its checked state.
const CHECKBOX: StaticClass = class!(
    "tf-checkbox peer size-4 shrink-0 appearance-none rounded-[4px] border border-border",
    "bg-background motion-safe:transition-colors outline-hidden",
    "checked:border-primary checked:bg-primary indeterminate:bg-primary indeterminate:border-primary",
    "aria-invalid:border-destructive aria-invalid:focus-visible:ring-destructive/25",
    "focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/15",
    "checked:focus-visible:inset-ring-1 checked:focus-visible:inset-ring-primary-foreground",
    "disabled:pointer-events-none",
);

/// A styled native checkbox.
///
/// Pass input attributes and event handlers through `attrs`. Classes apply to the
/// wrapper, while other attributes go on the `<input>`. Use `checked` for the initial
/// state. Load the shared Foundations script to initialize indeterminate inputs.
///
/// ```ignore
/// view! {
///     <div class="flex items-center gap-2">
///         let terms = element_id(cx);
///         checkbox(attrs: attributes! { id=(&terms) name="terms" checked="" })
///         label(attrs: attributes! { for=(&terms) }, "Accept terms")
///     </div>
/// }
/// ```
#[component]
pub async fn checkbox(
    cx: &Cx,
    #[default] indeterminate: bool,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    // The checkmark cannot be drawn by the `<input>` itself, which renders no
    // children or pseudo-elements: it is a sibling icon overlaid on the
    // control, revealed by the input's `peer` state while checked.
    Ok(view! {
        <span
            class=(class!(
                "peer relative inline-flex shrink-0 has-[:disabled]:opacity-50",
                attrs.remove("class"),
            ))
        >
            <input type="checkbox" data-mixed=(indeterminate.then_some("true")) class=(CHECKBOX) (attrs)>
            icon(
                data: iconify_icon!("lucide:check"),
                attrs: attributes! {
                    class="pointer-events-none absolute inset-0 m-auto size-3.5 \
                        text-primary-foreground opacity-0 peer-checked:opacity-100 peer-indeterminate:hidden"
                }
            )
            <span aria-hidden="true" class="pointer-events-none absolute inset-0 m-auto h-0.5 w-2.5 rounded-full bg-primary-foreground opacity-0 peer-indeterminate:opacity-100"></span>
        </span>
    })
}
