use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Timed segments that follow playback and seek to the selected passage.
#[component]
pub async fn transcription(
    cx: &Cx,
    /// Nonnegative start times in seconds, speaker labels and text.
    segments: &[(f64, &str, &str)],
    /// HTML ID of the associated media element.
    #[default]
    player_id: &str,
    /// Accessible title.
    #[default("Transcript")]
    title: &str,
    /// Begin playback after seeking.
    #[default]
    play_on_seek: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <section
            data-slot="transcription"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
            data-player=(player_id)
            data-play=(play_on_seek.to_string())
        >
            <strong>(title)</strong>
            if segments.is_empty() {
                <p>"No transcript available."</p>
            }
            <ol class="grid max-h-72 gap-1 overflow-auto">
                for &(start, speaker, text) in segments {
                    <li>
                        <button
                            type="button"
                            data-seconds=(start.to_string())
                            class="flex w-full items-start gap-3 rounded-lg px-2 py-2 text-left hover:bg-muted aria-current:bg-muted"
                        >
                            <span
                                class="shrink-0 text-xs tabular-nums text-muted-foreground"
                            >
                                (format!("{}:{:02}", start as u64 / 60, start as u64 % 60))
                            </span>
                            <span class="min-w-0 break-words">
                                if !speaker.is_empty() {
                                    <strong class="block text-xs">(speaker)</strong>
                                }
                                (text)
                            </span>
                        </button>
                    </li>
                }
            </ol>
            <p role="status" class="text-xs text-muted-foreground empty:hidden"></p>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const rows = [...root.querySelectorAll("[data-seconds]")];
                    const status = root.querySelector("[role=status]");
                    let current;
                    function highlight(row) {
                        if (current === row) return;
                        current?.removeAttribute("aria-current");
                        current = row;
                        if (row) row.setAttribute("aria-current", "true");
                    }
                    function connect() {
                        const media = document.getElementById(root.dataset.player);
                        function sync() {
                            highlight(rows.findLast(row => Number(row.dataset.seconds) <= media.currentTime));
                        }
                        if (media instanceof HTMLMediaElement) {
                            media.addEventListener("timeupdate", sync);
                            media.addEventListener("seeked", sync);
                            sync();
                        }
                        rows.forEach((row, index) => row.onclick = async () => {
                            const seconds = Number(row.dataset.seconds);
                            root.dispatchEvent(new CustomEvent("transcriptseek", { bubbles:true, detail:{seconds, index} }));
                            highlight(row);
                            if (!root.dataset.player) return;
                            try {
                                if (!(media instanceof HTMLMediaElement) || media.error) throw new Error();
                                media.currentTime = seconds;
                                if (root.dataset.play === "true") await media.play();
                                status.textContent = "";
                            } catch {
                                status.textContent = "Could not start playback. Check the player and its source.";
                            }
                        });
                    }
                    if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", connect, {once:true});
                    else connect();
                })();
            "#,
                ))
            </script>
        </section>
    })
}
