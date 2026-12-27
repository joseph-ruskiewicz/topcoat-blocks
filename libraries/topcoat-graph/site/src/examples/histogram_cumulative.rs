use crate::components::histogram::histogram;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            histogram(
                label: "Wait time in minutes",
                samples: vec![
                    0.,
                    2.,
                    3.,
                    3.,
                    4.,
                    4.,
                    4.,
                    5.,
                    5.,
                    5.,
                    5.,
                    6.,
                    6.,
                    6.,
                    7.,
                    7.,
                    8.,
                    10.,
                ],
                bins: 5,
                cumulative: true,
                show_labels: true
            )
        },
    )
}
