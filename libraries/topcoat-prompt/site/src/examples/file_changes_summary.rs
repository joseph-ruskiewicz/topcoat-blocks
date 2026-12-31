use crate::components::file_changes::file_changes;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        file_changes(
            attrs: attributes! { class="max-w-xl" },
            files: &[
                ("src/main.rs", "Modified", "-let size = 1;\n+let size = 2;"),
                ("README.md", "Added", "+Quick start"),
                ("old.png", "Deleted", ""),
            ]
        )
    })
}
