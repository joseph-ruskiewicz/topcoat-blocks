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
                values: vec![
                    1.,
                    3.,
                    2.,
                    0.,
                    5.,
                    9.,
                    7.,
                    0.,
                    0.,
                    2.,
                    6.,
                    3.,
                    9.,
                    4.,
                    0.,
                    1.,
                    3.,
                    6.,
                    2.,
                    5.,
                    7.,
                    1.,
                    0.,
                    2.,
                    8.,
                    4.,
                    2.,
                    0.,
                    9.,
                ],
                maximum: 12.,
                color: "#0d9488"
            )
        },
    )
}
