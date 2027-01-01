use crate::components::agent_run::agent_run;
use crate::components::topcoat_agent::AgentRun;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = {
        let mut run = AgentRun::new(&["Load changes", "Run checks", "Report results"]);
        run.advance();
        run
    };
    Ok(view! { agent_run(data: data, title: "Resumed run") })
}
