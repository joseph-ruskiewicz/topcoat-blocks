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
            interactive_legend: true,
            show_labels: false
        )
    })
}
