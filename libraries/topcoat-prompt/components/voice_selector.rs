use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Select a speech synthesis voice and preview a short phrase.
#[component]
pub async fn voice_selector(
    cx: &Cx,
    /// Form field name.
    #[default("voice")]
    name: &str,
    /// Fixed (voice ID, label) pairs. Empty uses browser voices.
    #[default]
    voices: &[(&str, &str)],
    /// Initial voice ID or browser voice URI.
    #[default]
    selected: &str,
    /// Language prefix or full language tag.
    #[default]
    language: &str,
    /// Optional sample text for browser voices.
    #[default]
    preview: &str,
    /// Lock selection.
    #[default]
    disabled: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="voice-selector"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
            data-initial=(selected)
            data-language=(language)
        >
            <label class="grid gap-2">
                "Voice"
                <select
                    name=(name)
                    disabled=(disabled)
                    class="w-full min-w-0 rounded-lg border bg-background px-3 py-2"
                >
                    <option value="">"Default voice"</option>
                    for &(id, label) in voices {
                        <option value=(id) selected=(id == selected)>(label)</option>
                    }
                </select>
            </label>
            if voices.is_empty() && !disabled {
                if !preview.is_empty() {
                    <p data-sample="">(preview)</p>
                    <button
                        type="button"
                        class="justify-self-start rounded-lg border px-3 py-1.5"
                    >
                        "Preview voice"
                    </button>
                }
                <p role="status" class="text-xs text-muted-foreground"></p>
                <script>
                    (topcoat::view::Unescaped::new_unchecked(
                        r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const synth = window.speechSynthesis;
                    const select = root.querySelector("select");
                    const play = root.querySelector("button");
                    const note = root.querySelector("[role=status]");
                    const lang = root.dataset.language.toLowerCase();
                    if (!synth || !window.SpeechSynthesisUtterance) {
                        note.textContent = "Speech synthesis is unavailable in this browser.";
                        if (play) play.disabled = true;
                        return;
                    }
                    let preferred = root.dataset.initial;
                    let voices = [];
                    select.onchange = () => preferred = select.value;
                    function refresh() {
                        voices = synth.getVoices().filter(voice => !lang || voice.lang.toLowerCase() === lang ||
                            voice.lang.toLowerCase().startsWith(lang + "-"));
                        select.length = 1;
                        voices.forEach(v => select.add(new Option(v.name + " · " + v.lang, v.voiceURI)));
                        select.value = voices.some(v => v.voiceURI === preferred) ? preferred : "";
                        note.textContent = voices.length ? "Available voices: " + voices.length : "No matching voices listed. Using the browser default.";
                    }
                    synth.addEventListener("voiceschanged", refresh);
                    refresh();
                    if (play) play.onclick = () => {
                        const phrase = new SpeechSynthesisUtterance(root.querySelector("[data-sample]").textContent);
                        const voice = voices.find(v => v.voiceURI === select.value);
                        if (voice) phrase.voice = voice;
                        if (voice || lang) phrase.lang = voice?.lang || root.dataset.language;
                        play.disabled = true;
                        note.textContent = "Playing preview…";
                        phrase.onend = () => { play.disabled = false; note.textContent = "Preview finished."; };
                        phrase.onerror = () => { play.disabled = false; note.textContent = "Unable to play this voice."; };
                        synth.speak(phrase);
                    };
                })();
            "#,
                    ))
                </script>
            }
        </div>
    })
}
