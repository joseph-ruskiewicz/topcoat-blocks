use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, StaticClass, View, class, component, view},
};

/// Classes for a textarea that grows with its content. Browsers without content sizing
/// support keep the minimum height and scroll.
const TEXTAREA: StaticClass = class!(
    "field-sizing-content min-h-16 w-full rounded-lg border border-border",
    "bg-transparent px-3 py-2 text-sm motion-safe:transition-colors outline-hidden",
    "placeholder:text-muted-foreground",
    "focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/15",
    "aria-invalid:border-destructive aria-invalid:focus-visible:border-destructive aria-invalid:focus-visible:ring-destructive/15",
    "disabled:pointer-events-none disabled:opacity-50",
);

/// A text input for multiple lines.
///
/// Pass the initial value as children. `attrs` are forwarded to the `<textarea>`, with
/// extra classes added to its classes. It fills its container and grows with its
/// content where the browser supports this. Set `invalid: true` to show the error
/// border and focus ring.
///
/// ```ignore
/// view! {
///     textarea(name: "feedback", placeholder: "Tell us more")
/// }
/// ```
#[component]
pub async fn textarea(
    cx: &Cx,
    #[into]
    #[default]
    name: String,
    #[into]
    #[default]
    placeholder: String,
    #[default] readonly: bool,
    #[default] invalid: bool,
    #[into]
    #[default]
    rows: Option<u32>,
    #[into]
    #[default]
    maxlength: Option<u32>,
    /// Prevent editing and omit this field from form submission.
    #[default] disabled: bool,
    /// Require a value before the form can be submitted.
    #[default] required: bool,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    if !name.is_empty() {
        attrs.insert(cx, "name", name);
    }
    if !placeholder.is_empty() {
        attrs.insert(cx, "placeholder", placeholder);
    }
    if readonly {
        attrs.insert(cx, "readonly", true);
    }
    if invalid {
        attrs.insert(cx, "aria-invalid", "true");
    }
    if let Some(n) = rows {
        attrs.insert(cx, "rows", n);
    }
    if let Some(n) = maxlength {
        attrs.insert(cx, "maxlength", n);
    }
    if disabled {
        attrs.insert(cx, "disabled", true);
    }
    if required {
        attrs.insert(cx, "required", true);
    }
    Ok(view! {
        <textarea class=(class!(TEXTAREA, attrs.remove("class"))) (attrs)>
            (child)
        </textarea>
    })
}
