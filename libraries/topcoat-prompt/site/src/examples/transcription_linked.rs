use crate::components::audio_player::audio_player;
use crate::components::transcription::transcription;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 gap-3">
            audio_player(
                title: "Glass bells",
                src: "/media/bells.wav",
                player_id: "transcription-bells"
            )
            transcription(
                player_id: "transcription-bells",
                play_on_seek: true,
                title: "Sound cues",
                segments: &[
                    (0.0, "", "The bells begin"),
                    (1.7, "", "A second phrase"),
                    (3.4, "", "The last two strikes"),
                    (4.6, "", "The sound fades"),
                ]
            )
        </div>
    })
}
