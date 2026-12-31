use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// An accessible audio player with native playback, optional speed control and a download link.
#[component]
pub async fn audio_player(
    cx: &Cx,
    /// URL of the audio file.
    src: &str,
    /// Accessible name for the recording.
    title: &str,
    /// Unique ID for the audio element when a transcript targets it.
    #[default]
    player_id: &str,
    /// Offer slow and fast playback.
    #[default]
    speed_control: bool,
    /// Offer the original recording for download.
    #[default]
    download: bool,
    /// Repeat playback.
    #[default]
    repeat: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <section
            data-slot="audio-player"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <strong class="break-words">(title)</strong>
            <audio
                controls=(true)
                preload="metadata"
                src=(src)
                aria-label=(title)
                class="w-full min-w-0"
                if !player_id.is_empty() {
                    id=(player_id)
                }
                if repeat {
                    loop=(true)
                }
            >
                <a href=(src)>"Open recording"</a>
            </audio>
            if speed_control || download {
                <div class="flex flex-wrap items-center justify-between gap-2">
                    if speed_control {
                        <label>
                            "Speed "
                            <select
                                class="rounded-md border border-border bg-background p-1"
                            >
                                for rate in ["0.5", "0.75", "1", "1.25", "1.5", "2"] {
                                    <option value=(rate) selected=(rate == "1")>
                                        (rate)
                                        "×"
                                    </option>
                                }
                            </select>
                        </label>
                    }
                    if download {
                        <a class="underline" href=(src) download="">"Download"</a>
                    }
                </div>
            }
            <p role="status" class="text-xs text-muted-foreground empty:hidden"></p>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const media = root.querySelector("audio");
                    const speed = root.querySelector("select");
                    if (speed) {
                        speed.onchange = () => media.playbackRate = Number(speed.value);
                        media.onratechange = () => speed.value = String(media.playbackRate);
                    }
                    function failed() {
                        root.querySelector("[role=status]").textContent = "Audio unavailable. Check the file or format.";
                    }
                    media.addEventListener("error", failed);
                    if (media.error) failed();
                })();
            "#,
                ))
            </script>
        </section>
    })
}
