use crate::components::calendar_heatmap::calendar_heatmap;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            calendar_heatmap(
                label: "Contributions in February",
                year: 2024,
                month: 2,
                values: vec![]
            )
        },
    )
}
