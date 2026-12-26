use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn item(
    cx: &Cx,
    #[default] title: &str,
    #[default] description: &str,
    #[default] size: ItemSize,
    #[default] variant: ItemVariant,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    let size = match size {
        ItemSize::Sm => "sm",
        ItemSize::Md => "md",
        ItemSize::Lg => "lg",
    };
    let variant = match variant {
        ItemVariant::Plain => "plain",
        ItemVariant::Outline => "outline",
        ItemVariant::Muted => "muted",
    };
    Ok(view! {
        <div class=(class!("tf-item", attrs.remove("class"))) data-size=(size) data-variant=(variant) (attrs)>
            if !title.is_empty() || !description.is_empty() { <div class="tf-item-content">
                <strong>(title)</strong>
                <p>(description)</p>
            </div> }
            (child)
        </div>
    })
}

#[derive(Default, Clone, Copy)]
pub enum ItemVariant {
    Plain,
    #[default]
    Outline,
    Muted,
}
#[derive(Default, Clone, Copy)]
pub enum ItemSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[component]
pub async fn item_media(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! { <div class=(class!("tf-item-media", attrs.remove("class"))) (attrs)>(child)</div> })
}

#[component]
pub async fn item_content(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(
        view! { <div class=(class!("tf-item-content", attrs.remove("class"))) (attrs)>(child)</div> },
    )
}

#[component]
pub async fn item_actions(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(
        view! { <div class=(class!("tf-item-actions", attrs.remove("class"))) (attrs)>(child)</div> },
    )
}

#[component]
pub async fn item_group(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! { <div class=(class!("tf-item-group", attrs.remove("class"))) (attrs)>(child)</div> })
}
