use crate::components::box_plot::box_plot;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            box_plot(
                label: "Delivery times in minutes",
                groups: vec![
                    ("Bike".into(), vec![8., 11., 14., 15., 16., 19., 36.]),
                    ("Van".into(), vec![13., 18., 19., 24., 31.]),
                    ("Car".into(), vec![8., 12., 14., 21., 23.]),
                ],
                show_outliers: false
            )
        },
    )
}
