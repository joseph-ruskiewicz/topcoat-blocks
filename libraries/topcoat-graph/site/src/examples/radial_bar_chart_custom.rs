use crate::components::radial_bar_chart::radial_bar_chart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        radial_bar_chart(
            label: "Project progress",
            items: vec![
                ("Design".into(), 92.),
                ("Build".into(), 74.),
                ("Review".into(), 46.),
            ],
            colors: vec!["#0f766e".into(), "#8b5cf6".into(), "#db2777".into()],
            track: false
        )
    })
}
