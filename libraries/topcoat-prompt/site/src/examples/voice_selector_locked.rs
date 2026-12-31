use crate::components::voice_selector::voice_selector;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        voice_selector(
            voices: &[("sage", "Sage · Calm")],
            selected: "sage",
            disabled: true
        )
    })
}
