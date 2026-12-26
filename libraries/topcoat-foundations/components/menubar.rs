use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn menubar(
    cx: &Cx,
    label: &str,
    #[default(&[])] menus: &[(&str, &[&str])],
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            class=(class!("tf-menubar", attrs.remove("class")))
            role="menubar"
            aria-label=(label)
            (attrs)
        >
            for (i, (title, actions)) in menus.iter().enumerate() {
                <div>
                    <button
                        type="button"
                        role="menuitem"
                        tabindex=(if i == 0 { "0" } else { "-1" })
                        aria-haspopup="menu"
                        aria-expanded="false"
                    >
                        (*title)
                    </button>
                    <div role="menu" aria-label=(*title) popover="auto">
                        for action in *actions {
                            <button type="button" role="menuitem" tabindex="-1">
                                (*action)
                            </button>
                        }
                    </div>
                </div>
            }
            (child)
        </div>
    })
}

/// Compose with menu_action, menu_group and menu_submenu from context_menu.
#[component]
pub async fn menubar_menu(cx: &Cx, label: &str, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <div>
            <button type="button" role="menuitem" tabindex="-1" aria-haspopup="menu" aria-expanded="false">(label)</button>
            <div role="menu" aria-label=(label) popover="auto">(child)</div>
        </div>
    })
}
