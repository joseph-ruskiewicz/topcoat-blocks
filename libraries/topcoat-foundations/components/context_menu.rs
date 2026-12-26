use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn context_menu(
    cx: &Cx,
    label: &str,
    #[default(&[])] actions: &[&str],
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div class=(class!("tf-context_menu", attrs.remove("class"))) (attrs)>
            <button type="button" aria-haspopup="menu" aria-expanded="false">
                (label)
            </button>
            <div role="menu" aria-label=(label) popover="auto">
                for action in actions {
                    <button type="button" role="menuitem" tabindex="-1">
                        (*action)
                    </button>
                }
                (child)
            </div>
        </div>
    })
}

/// The same item helpers work inside a menubar menu or a context menu.
#[component]
pub async fn menu_action(
    cx: &Cx,
    value: &str,
    label: &str,
    /// A key combination such as Control+Shift+S, active while this menu has focus.
    #[default]
    shortcut: &str,
    #[default] disabled: bool,
    #[default] checked: Option<bool>,
    #[default] radio_group: &str,
    #[default] destructive: bool,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    let role = if !radio_group.is_empty() {
        "menuitemradio"
    } else if checked.is_some() {
        "menuitemcheckbox"
    } else {
        "menuitem"
    };
    let state = (role != "menuitem").then(|| checked.unwrap_or(false).to_string());
    Ok(view! {
        <button type="button" role=(role) tabindex="-1" disabled=(disabled)
            aria-keyshortcuts=((!shortcut.is_empty()).then_some(shortcut))
            data-value=(value) data-label=(label) data-radio=(radio_group)
            data-destructive=(destructive.to_string()) aria-checked=(state)>
            (child) (label)
            if !shortcut.is_empty() { <kbd>(shortcut)</kbd> }
        </button>
    })
}
#[component]
pub async fn menu_group(cx: &Cx, label: &str, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! { <div role="group" aria-label=(label)><strong>(label)</strong>(child)</div> })
}
#[component]
pub async fn menu_submenu(cx: &Cx, label: &str, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <div>
            <button type="button" role="menuitem" tabindex="-1" aria-haspopup="menu" aria-expanded="false">(label)<span aria-hidden="true">"›"</span></button>
            <div role="menu" aria-label=(label) popover="auto">(child)</div>
        </div>
    })
}
