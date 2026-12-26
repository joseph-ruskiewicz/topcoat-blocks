use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};

/// Group related checkboxes with optional selection limits.
/// Place a checkbox with `select_all: true` inside the group for bulk selection.
/// The parent is excluded from counts and form submission.
#[component]
pub async fn checkbox_group(
    cx: &Cx,
    label: &str,
    #[default] name: &str,
    #[default] min: usize,
    #[default] max: usize,
    #[default] disabled: bool,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <fieldset
            aria-label=(label)
            disabled=(disabled)
            data-name=(name)
            data-min=(min)
            data-max=(max)
            class=(class!("tf-checkbox_group grid min-w-0 gap-3 border-0 p-0 m-0", attrs.remove("class")))
            (attrs)
        >
            (child)
        </fieldset>
    })
}
