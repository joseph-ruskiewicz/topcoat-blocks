use crate::components::agent_run::agent_run;
use crate::components::topcoat_agent::AgentRun;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = AgentRun::new(&["Read sources", "Check references", "Write summary"]);
    Ok(view! { agent_run(data: data, title: "Research run") })
}
