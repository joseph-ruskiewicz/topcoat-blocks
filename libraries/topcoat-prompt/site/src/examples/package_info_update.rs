use crate::components::package_info::package_info;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        package_info(
            name: "studio-kit",
            version: "1.2.0",
            latest: "1.3.0",
            command: "npm install studio-kit@1.3.0"
        )
    })
}
