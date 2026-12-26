use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    view::{Attributes, Child, View, class, component, view},
};

/// Filter rich options in a popup or inline list. Use select_option and
/// select_group from foundation_select. Multiple selections repeat the form name.
#[component]
pub async fn combobox(
    cx: &Cx,
    label: &str,
    #[default("Search…")] placeholder: &str,
    #[default("No results")] empty: &str,
    #[default] name: &str,
    #[default] selected: &str,
    #[default] multiple: bool,
    #[default] inline: bool,
    #[default(true)] auto_highlight: bool,
    #[default(true)] clearable: bool,
    #[default] disabled: bool,
    #[default] invalid: bool,
    #[default] required: bool,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div class=(class!("tf-picker tf-combobox", attrs.remove("class")))
            data-auto=(auto_highlight.to_string()) data-inline=(inline.to_string()) (attrs)>
            <div data-control="">
                <span data-tags=""></span>
                <input type="text" role="combobox" autocomplete="off" aria-autocomplete="list"
                    aria-label=(label) aria-expanded=(inline.to_string()) placeholder=(placeholder)
                    aria-invalid=(invalid.to_string()) aria-required=(required.to_string()) disabled=(disabled)>
                if clearable {
                    <button type="button" data-clear="" aria-label="Clear selection" hidden=(true) disabled=(disabled)>"×"</button>
                }
                if !inline {
                    <button type="button" data-expand="" aria-label="Toggle options" tabindex="-1" disabled=(disabled)>
                        icon(data: iconify_icon!("lucide:chevron-down"))
                    </button>
                }
            </div>
            <div popover=((!inline).then_some("manual")) role="listbox"
                aria-label=(label) aria-multiselectable=(multiple.to_string())>
                (child)
                <div data-empty="" role="status" hidden=(true)>(empty)</div>
            </div>
            <select aria-hidden="true" data-form="" name=((!name.is_empty()).then_some(name)) data-selected=(selected)
                aria-label=(label) tabindex="-1" required=(required) multiple=(multiple) disabled=(disabled)></select>
        </div>
    })
}
