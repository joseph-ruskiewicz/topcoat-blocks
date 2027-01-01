use super::button::{ButtonType, ButtonVariant, button};
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

/// Switch between workspace pages with a collapsible menu.
#[component]
pub async fn app_navigation(
    cx: &Cx,
    /// Workspace heading.
    workspace: &str,
    /// Page labels and summaries.
    pages: &[(&str, &str)],
    /// Hide page choices initially.
    #[default]
    collapsed: bool,
    /// Place navigation above content.
    #[default]
    horizontal: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tp-pattern" data-slot="app-navigation">
            <div class="tp-stack">
                <div class="tp-row">
                    <h2>(workspace)</h2>
                    button(
                        button_type: ButtonType::Button,
                        variant: ButtonVariant::Outline,
                        attrs: attributes! {
                            class="tp-btn"
                            aria-expanded=(if collapsed { "false" } else { "true" })
                        },
                        "Menu"
                    )
                </div>
                <div class=(if horizontal { "tp-stack" } else { "tp-layout" })>
                    <nav
                        aria-label=(workspace)
                        hidden=(collapsed)
                        class=(if horizontal { "tp-row" } else { "tp-stack" })
                    >
                        for (i, &(name, _)) in pages.iter().enumerate() {
                            button(
                                button_type: ButtonType::Button,
                                variant: ButtonVariant::Outline,
                                attrs: attributes! {
                                    class="tp-btn"
                                    aria-pressed=(if i == 0 { "true" } else { "false" })
                                },
                                (name)
                            )
                        }
                    </nav>
                    <div aria-live="polite">
                        for (i, &(name, summary)) in pages.iter().enumerate() {
                            <article hidden=(i != 0)>
                                <h3>(name)</h3>
                                <p>(summary)</p>
                            </article>
                        }
                    </div>
                </div>
            </div>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const get = selector => root.querySelector(selector);
                    const emit = (name,detail) => root.dispatchEvent(new CustomEvent(name,{detail,bubbles:true,cancelable:true}));
                    const menu=get("button"), nav=get("nav");
                    menu.onclick=()=>{nav.hidden=!nav.hidden;menu.setAttribute("aria-expanded",String(!nav.hidden));};
                    const buttons=[...nav.querySelectorAll("button")];
                    buttons.forEach((b,index)=>b.onclick=()=>{
                        buttons.forEach(el=>el.setAttribute("aria-pressed",String(el===b)));
                        root.querySelectorAll("article").forEach((el,i)=>el.hidden=i!==index);
                        emit("navigationchange",{index,label:b.textContent});
                    });
                })();
            "#,
                ))
            </script>
        </section>
    })
}
