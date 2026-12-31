use crate::components::environment_variables::environment_variables;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        environment_variables(
            title: "Development",
            open: true,
            entries: &[("PORT", Some("4000")), ("THEME", Some("system"))]
        )
    })
}
