use crate::components::waterfall_chart::waterfall_chart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            waterfall_chart(
                label: "Monthly cash flow",
                steps: vec![
                    ("Start".into(), Some(48.)),
                    ("Sales".into(), Some(26.)),
                    ("Fees".into(), Some(-8.)),
                    ("Gross".into(), None),
                    ("Rent".into(), Some(-14.)),
                    ("End".into(), None),
                ],
                legend: true,
                interactive_legend: true
            )
        },
    )
}
