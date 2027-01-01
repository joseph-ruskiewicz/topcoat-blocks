use crate::components::task_planner::task_planner;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { task_planner(title: "New project") })
}
