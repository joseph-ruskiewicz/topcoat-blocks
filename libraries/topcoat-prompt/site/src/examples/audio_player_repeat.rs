use crate::components::audio_player::audio_player;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        audio_player(src: "/media/bells.wav", title: "Repeating bells", repeat: true)
    })
}
