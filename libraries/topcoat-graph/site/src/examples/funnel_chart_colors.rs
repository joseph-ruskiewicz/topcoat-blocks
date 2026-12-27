use crate::components::funnel_chart::funnel_chart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        funnel_chart(
            label: "Trial conversion",
            items: vec![
                ("Visits".into(), 960.),
                ("Trial".into(), 620.),
                ("Setup".into(), 420.),
                ("Paid".into(), 185.),
            ],
            colors: vec![
                "#115e59".into(),
                "#0f766e".into(),
                "#0d9488".into(),
                "#2dd4bf".into(),
            ]
        )
    })
}
