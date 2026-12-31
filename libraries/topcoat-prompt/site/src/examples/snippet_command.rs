use crate::components::snippet::snippet;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        snippet(
            attrs: attributes! { class="max-w-xl" },
            text: "cargo add topcoat",
            prompt: "$"
        )
    })
}
