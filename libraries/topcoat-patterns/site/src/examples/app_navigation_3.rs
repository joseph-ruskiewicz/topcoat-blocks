use crate::components::app_navigation::app_navigation;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            app_navigation(
                workspace: "Operations",
                pages: &[("Inbox", "No pending requests"), ("Queue", "5 jobs scheduled")],
                collapsed: true
            )
        },
    )
}
