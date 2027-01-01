use super::button::{ButtonType, ButtonVariant, button};
use super::topcoat_sidebar::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn side_nav(
    cx: &Cx,
    data: Sidebar,
    /// Heading for this instance.
    #[default("Navigation")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-sidebar">
            <div class="tools">
                <strong>(title)</strong>
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { aria-expanded="true" },
                    "Collapse"
                )
            </div>
            <div class="split">
                <nav aria-label="Project">
                    for (i, (name, text)) in data.items.iter().enumerate() {
                        button(
                            button_type: ButtonType::Button,
                            variant: ButtonVariant::Outline,
                            attrs: attributes! {
                                aria-label=(name)
                                data-text=(text)
                                aria-pressed=((i == data.active).to_string())
                            },
                            <b>((i + 1).to_string())</b>
                            <span>(name)</span>
                        )
                    }
                </nav>
                <article>
                    <h2></h2>
                    <p></p>
                </article>
            </div>
        </section>
        (child)
    })
}
