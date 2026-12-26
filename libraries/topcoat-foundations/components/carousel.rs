use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};
#[component]
pub async fn carousel(
    cx: &Cx,
    label: &str,
    #[default] vertical: bool,
    #[default(true)] wrap: bool,
    #[default(1)] per_view: usize,
    #[default] child: Child<'_>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <section
            class=(class!("tf-carousel", attrs.remove("class")))
            aria-label=(label)
            data-vertical=(vertical.to_string()) data-wrap=(wrap.to_string()) data-per-view=(per_view.max(1))
            aria-roledescription="carousel"
            (attrs)
        >
            <div data-slides="">(child)</div>
            <div data-controls="">
                <button type="button" data-step="-1">"Previous"</button>
                <span aria-live="polite"></span>
                <button type="button" data-step="1">"Next"</button>
            </div>
        </section>
    })
}
