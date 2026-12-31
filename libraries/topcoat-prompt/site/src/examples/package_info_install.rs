use crate::components::package_info::package_info;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        package_info(
            attrs: attributes! { class="max-w-xl" },
            name: "topcoat",
            version: "0.12.1",
            description: "Build web interfaces in Rust.",
            command: "cargo add topcoat",
            license: "MIT"
        )
    })
}
