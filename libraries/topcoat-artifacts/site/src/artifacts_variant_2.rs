use crate::components::artifact_viewer::artifact_viewer;
use crate::components::topcoat_artifacts::Artifacts;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Artifacts::new(
        &[
            ("Original", "Delivery in 5 days"),
            ("Revised", "Delivery in 3 days"),
        ],
        1,
    )
    .unwrap();
    Ok(view! { artifact_viewer(data: data, title: "Compare drafts") })
}
