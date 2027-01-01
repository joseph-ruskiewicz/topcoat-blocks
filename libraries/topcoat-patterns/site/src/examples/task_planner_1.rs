use crate::components::task_planner::task_planner;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            task_planner(
                title: "Launch checklist",
                tasks: &[
                    ("Review copy", true),
                    ("Test on mobile", false),
                    ("Publish", false),
                ]
            )
        },
    )
}
