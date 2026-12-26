use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, StaticClass, View, class, component, view},
};

/// Classes that align label content and reflect the disabled state of a nearby or
/// nested control.
const LABEL: StaticClass = class!(
    "flex items-center gap-2 text-sm leading-none font-medium select-none",
    "peer-disabled:pointer-events-none peer-disabled:opacity-50",
    "peer-has-[:disabled]:pointer-events-none peer-has-[:disabled]:opacity-50",
    "has-[+:disabled]:pointer-events-none has-[+:disabled]:opacity-50",
    "has-[:disabled]:pointer-events-none has-[:disabled]:opacity-50",
);

/// A label for a form control.
///
/// Wrap the control or pass a `for` attribute matching its `id`. Create the id with
/// [`element_id`](topcoat::view::element_id). Pass the label text as children. `attrs`
/// are forwarded to the `<label>`, with extra classes added to its classes.
///
/// ```ignore
/// view! {
///     <div class="flex flex-col gap-2">
///         let email = element_id(cx);
///         label(for_id: &email, "Email")
///         input(attrs: attributes! { id=(&email) type="email" })
///     </div>
/// }
/// ```
#[component]
pub async fn label(
    cx: &Cx,
    #[into]
    #[default]
    for_id: String,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    if !for_id.is_empty() {
        attrs.insert(cx, "for", for_id);
    }
    Ok(view! {
        <label class=(class!(LABEL, attrs.remove("class"))) (attrs)>(child)</label>
    })
}
