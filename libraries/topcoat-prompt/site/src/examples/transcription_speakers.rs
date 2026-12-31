use crate::components::transcription::transcription;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        transcription(
            attrs: attributes! { class="max-w-xl" },
            title: "Design review",
            segments: &[
                (0.0, "Sam", "How did the prototype test go?"),
                (4.0, "Lee", "People found the new search faster."),
                (9.0, "Sam", "Let’s try it on mobile."),
            ]
        )
    })
}
