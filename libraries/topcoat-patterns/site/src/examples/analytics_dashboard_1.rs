use crate::components::analytics_dashboard::analytics_dashboard;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            analytics_dashboard(
                title: "Store overview",
                metrics: &[
                    ("Orders", 82, 94, 126),
                    ("Returns", 9, 8, 5),
                    ("Customers", 60, 84, 112),
                ]
            )
        },
    )
}
