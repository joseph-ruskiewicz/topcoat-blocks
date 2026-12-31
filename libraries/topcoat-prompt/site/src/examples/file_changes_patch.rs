use crate::components::file_changes::file_changes;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        file_changes(
            open: true,
            files: &[
                ("config.toml", "Modified", "@@ -1 +1 @@\n-retries = 1\n+retries = 3"),
            ]
        )
    })
}
