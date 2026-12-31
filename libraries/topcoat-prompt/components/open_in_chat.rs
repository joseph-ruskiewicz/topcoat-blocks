use super::copy_button::copy_button;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Copy a prompt or open it in a chat destination chosen by the reader.
#[component]
pub async fn open_in_chat(
    cx: &Cx,
    /// Public text to copy or pass to a destination.
    prompt: &str,
    /// Trusted HTTPS URL templates with a {prompt} placeholder.
    #[default]
    destinations: &[(&str, &str)],
    /// Text for the disclosure.
    #[default("Open in chat")]
    label: &str,
    /// Show the destination list initially.
    #[default]
    open: bool,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <div
            data-slot="open-in-chat"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <div class="flex items-center gap-2">
                <p
                    class="min-w-0 flex-1 whitespace-pre-wrap break-words"
                    data-prompt=""
                >
                    (prompt)
                </p>
                copy_button(text: prompt, label: "Copy prompt")
            </div>
            if !destinations.is_empty() {
                <details open=(open)>
                    <summary class="cursor-pointer font-medium">(label)</summary>
                    <div class="mt-2 grid gap-1">
                        for &(name, template) in destinations {
                            if template.starts_with("https://") {
                                <a
                                    data-template=(template)
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="rounded-md border border-border px-3 py-2 hover:bg-muted"
                                >
                                    (name)
                                </a>
                            }
                        }
                    </div>
                    <script>
                        (topcoat::view::Unescaped::new_unchecked(
                            r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const prompt = root.parentElement.querySelector("[data-prompt]").textContent;
                    for (const link of root.querySelectorAll("[data-template]")) {
                        const template = link.dataset.template;
                        try {
                            const url = new URL(template.replaceAll("{prompt}", encodeURIComponent(prompt)));
                            const original = new URL(template);
                            if (url.protocol !== "https:" || url.origin !== original.origin || url.username || url.password) throw new Error();
                            link.href = url.href;
                            link.onclick = event => {
                                const proceed = link.dispatchEvent(new CustomEvent("chatopen", {
                                    bubbles:true, cancelable:true, detail:{label:link.textContent, prompt}
                                }));
                                if (!proceed) event.preventDefault();
                            };
                        } catch { link.remove(); }
                    }
                })();
            "#,
                        ))
                    </script>
                </details>
            }
        </div>
    })
}
