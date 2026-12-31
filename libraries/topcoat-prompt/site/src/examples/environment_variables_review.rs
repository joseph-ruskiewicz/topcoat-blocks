use crate::components::environment_variables::environment_variables;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        environment_variables(
            attrs: attributes! { class="max-w-xl" },
            entries: &[
                ("APP_MODE", Some("preview")),
                ("API_KEY", Some("")),
                ("REGION", None),
            ]
        )
    })
}
