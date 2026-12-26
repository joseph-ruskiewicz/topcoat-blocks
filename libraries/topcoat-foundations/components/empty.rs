use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn empty(
    cx: &Cx,
    #[default] title: &str,
    #[default] description: &str,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div class=(class!("tf-empty", attrs.remove("class"))) (attrs)>
            if !title.is_empty() { <strong>(title)</strong> }
            if !description.is_empty() { <p>(description)</p> }
            (child)
        </div>
    })
}

#[component]
pub async fn empty_media(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! { <div class=(class!("tf-empty-media", attrs.remove("class"))) (attrs)>(child)</div> })
}

#[component]
pub async fn empty_actions(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(
        view! { <div class=(class!("tf-empty-actions", attrs.remove("class"))) (attrs)>(child)</div> },
    )
}

#[component]
pub async fn empty_header(
    cx: &Cx,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(
        view! { <div class=(class!("tf-empty-header", attrs.remove("class"))) (attrs)>(child)</div> },
    )
}
