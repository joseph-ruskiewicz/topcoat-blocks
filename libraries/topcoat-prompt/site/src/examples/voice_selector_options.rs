use crate::components::voice_selector::voice_selector;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        voice_selector(
            name: "narrator",
            voices: &[
                ("alder", "Alder · Warm"),
                ("brook", "Brook · Clear"),
                ("sage", "Sage · Calm"),
            ],
            selected: "brook",
            attrs: attributes! { class="max-w-md" }
        )
    })
}
