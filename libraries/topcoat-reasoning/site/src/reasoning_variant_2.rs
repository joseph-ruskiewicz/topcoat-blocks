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
        ("Option A", "Downtown"),
        ("Option B", "Riverside"),
        ("Decision", "Riverside has more space"),
    ]);
    Ok(view! { decision_log(data: data, title: "Location choice") })
}
