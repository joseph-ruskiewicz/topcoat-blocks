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
            maximum: 120.,
            center: "120 hrs",
            animated: true
        )
    })
}
