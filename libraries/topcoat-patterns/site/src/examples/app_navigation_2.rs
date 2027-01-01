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
                workspace: "Library",
                pages: &[
                    ("Reading", "Chapter 3 · The garden"),
                    ("Saved", "2 books for later"),
                ],
                horizontal: true
            )
        },
    )
}
