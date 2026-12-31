use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Dictate into an editable text field or type when speech recognition is unavailable.
#[component]
pub async fn speech_input(
    cx: &Cx,
    /// Form field name for the transcript.
    #[default("transcript")]
    name: &str,
    /// Recognition language tag.
    #[default("en-US")]
    language: &str,
    /// Continue after a pause when the browser supports it.
    #[default]
    continuous: bool,
    /// Starting text, also editable by keyboard.
    #[default]
    value: &str,
    /// A nonempty sample replaces live recognition with a local demonstration.
    #[default]
    sample: &str,
    /// Disable both dictation and editing.
    #[default]
    disabled: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="speech-input"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
            data-language=(language)
            data-continuous=(continuous.to_string())
            data-sample=(sample)
        >
            <label class="grid gap-2">
                "Transcript"
                <textarea
                    rows="3"
                    name=(name)
                    disabled=(disabled)
                    placeholder="Type or dictate a message…"
                    class="w-full rounded-lg border bg-background px-3 py-2"
                >
                    (value)
                </textarea>
            </label>
            <p data-interim="" class="text-sm text-muted-foreground empty:hidden"></p>
            <div class="flex flex-wrap items-center gap-3">
                <button
                    type="button"
                    disabled=(disabled)
                    aria-pressed="false"
                    class="rounded-lg bg-primary px-3 py-2 text-primary-foreground disabled:opacity-50"
                >
                    (if sample.is_empty() {
                        "Start dictation"
                    } else {
                        "Simulate dictation"
                    })
                </button>
                <span role="status" class="text-xs text-muted-foreground">
                    (language)
                </span>
            </div>
            if !disabled {
                <script>
                    (topcoat::view::Unescaped::new_unchecked(
                        r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const Recognition = window.SpeechRecognition || window.webkitSpeechRecognition;
                    const field = root.querySelector("textarea");
                    const button = root.querySelector("button");
                    const status = root.querySelector("[role=status]");
                    const partial = root.querySelector("[data-interim]");
                    const sample = root.dataset.sample;
                    const label = button.textContent;
                    let session, timer;
                    function append(text) {
                        field.value += (field.value && !/\s$/.test(field.value) ? " " : "") + text.trim();
                        field.dispatchEvent(new Event("input", {bubbles:true}));
                    }
                    function finish(message) {
                        clearTimeout(timer);
                        session = null;
                        partial.textContent = "";
                        button.textContent = label;
                        button.setAttribute("aria-pressed", "false");
                        status.textContent = message;
                    }
                    function abort() {
                        const active = session;
                        finish("Stopped");
                        active?.abort?.();
                    }
                    if (!sample && !Recognition) {
                        button.disabled = true;
                        status.textContent = "Dictation unavailable. You can still type here.";
                        return;
                    }
                    button.onclick = () => {
                        if (session) {
                            if (sample) abort();
                            else session.stop();
                            return;
                        }
                        button.textContent = "Stop";
                        button.setAttribute("aria-pressed","true");
                        status.textContent = sample ? "Simulating…" : "Listening…";
                        if (sample) {
                            session = {};
                            partial.textContent = sample;
                            timer = setTimeout(() => { append(sample); finish("Sample added"); }, 900);
                            return;
                        }
                        try {
                            const active = session = new Recognition();
                            active.lang = root.dataset.language;
                            active.continuous = root.dataset.continuous === "true";
                            active.interimResults = true;
                            active.onresult = event => {
                                if (session !== active) return;
                                let interim = "";
                                for (let i = 0; i < event.results.length; i++) {
                                    const result = event.results[i];
                                    if (!result.isFinal) interim += result[0].transcript;
                                    else if (i >= event.resultIndex) append(result[0].transcript);
                                }
                                partial.textContent = interim;
                            };
                            active.onerror = event => {
                                if (session === active) finish(event.error === "not-allowed" ?
                                    "Microphone permission denied. You can still type." : "Dictation failed. Try again or type.");
                            };
                            active.onend = () => { if (session === active) finish("Stopped"); };
                            active.start();
                        } catch { finish("Unable to start. You can still type."); }
                    };
                    new ResizeObserver(() => { if (session && !root.getClientRects().length) abort(); }).observe(root);
                    window.addEventListener("pagehide", abort);
                    document.addEventListener("visibilitychange", () => { if (document.hidden && session) abort(); });
                })();
            "#,
                    ))
                </script>
            }
        </div>
    })
}
