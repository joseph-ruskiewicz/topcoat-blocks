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
                workspace: "Studio",
                pages: &[
                    ("Overview", "3 projects in progress"),
                    ("Team", "Mia and Sam are online"),
                    ("Reports", "Weekly summary ready"),
                ]
            )
        },
    )
}
