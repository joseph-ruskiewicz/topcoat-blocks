use crate::components::voice_selector::voice_selector;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        voice_selector(language: "en", preview: "The next train leaves at noon.")
    })
}
