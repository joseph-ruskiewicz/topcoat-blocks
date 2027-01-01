use crate::components::decision_log::decision_log;
use crate::components::topcoat_reasoning::DecisionLog;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = DecisionLog::new(&[
        ("Decision", "Ship on Friday"),
        ("Evidence", "All checks passed"),
    ]);
    Ok(view! { decision_log(data: data, title: "Release review") })
}
