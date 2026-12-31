use crate::components::speech_input::speech_input;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { speech_input(language: "en-US", value: "Meeting notes: ") })
}
