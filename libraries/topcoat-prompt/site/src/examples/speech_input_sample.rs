use crate::components::speech_input::speech_input;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        speech_input(
            name: "message",
            sample: "Please summarize the design review.",
            attrs: attributes! { class="max-w-lg" }
        )
    })
}
