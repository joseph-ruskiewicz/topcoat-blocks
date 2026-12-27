use crate::components::sankey::sankey;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        sankey(
            label: "Visitors by acquisition channel",
            links: vec![
                ("Search".into(), "Trial".into(), 55.),
                ("Social".into(), "Trial".into(), 28.),
                ("Social".into(), "Demo".into(), 21.),
                ("Email".into(), "Demo".into(), 34.),
            ],
            by_target: true
        )
    })
}
