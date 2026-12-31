use crate::components::audio_player::audio_player;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        audio_player(
            src: "/media/bells.wav",
            title: "Glass bells · 6 seconds",
            speed_control: true,
            download: true
        )
    })
}
