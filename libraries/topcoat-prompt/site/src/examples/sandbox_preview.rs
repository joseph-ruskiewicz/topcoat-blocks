use crate::components::sandbox::sandbox;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        sandbox(
            attrs: attributes! { class="max-w-xl" },
            title: "Generated card",
            html: "<h2>Weekly report</h2><p>24 new customers</p>",
            logs: "Rendered in 42 ms"
        )
    })
}
