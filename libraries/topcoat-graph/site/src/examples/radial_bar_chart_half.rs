use crate::components::{chart::ChartFormat, radial_bar_chart::radial_bar_chart};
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
            half: true,
            center: "Launch",
            value_format: ChartFormat::Percent
        )
    })
}
