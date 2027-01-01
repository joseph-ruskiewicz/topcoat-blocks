use super::button::{ButtonType, ButtonVariant, button};
use super::textarea::textarea;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

/// A conversation with starter prompts, an editable composer and a clear action.
#[component]
pub async fn chat_workspace(
    cx: &Cx,
    /// Conversation name.
    title: &str,
    /// Opening assistant message.
    welcome: &str,
    /// Optional starter prompts.
    #[default]
    prompts: &[&str],
    /// Optional response for offline examples.
    #[default]
    sample_reply: &str,
) -> Result<impl View> {
    Ok(view! {
        <section class="tp-pattern" data-slot="chat-workspace">
            <div class="tp-stack">
                <div class="tp-row">
                    <h2>(title)</h2>
                    button(
                        button_type: ButtonType::Button,
                        variant: ButtonVariant::Outline,
                        attrs: attributes! { class="tp-btn" data-clear="" },
                        "Clear"
                    )
                </div>
                <div role="log" aria-label="Conversation" class="tp-chat">
                    <p>(welcome)</p>
                </div>
                <div class="tp-row">
                    for text in prompts {
                        button(
                            button_type: ButtonType::Button,
                            variant: ButtonVariant::Outline,
                            attrs: attributes! { class="tp-btn" data-prompt="" },
                            (*text)
                        )
                    }
                </div>
                <form class="tp-stack" method="dialog" data-reply=(sample_reply)>
                    textarea(
                        name: "message",
                        required: true,
                        placeholder: "Ask a question…",
                        attrs: attributes! { aria-label="Message" }
                    )
                    button(
                        button_type: ButtonType::Submit,
                        variant: ButtonVariant::Primary,
                        attrs: attributes! { class="tp-primary" },
                        "Send"
                    )
                </form>
            </div>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const get = selector => root.querySelector(selector);
                    const emit = (name,detail) => root.dispatchEvent(new CustomEvent(name,{detail,bubbles:true,cancelable:true}));
                    const field = get("textarea"), log = get('[role="log"]');
                    function append(text, user=false) {
                        const line = document.createElement("p");
                        line.textContent = text;
                        line.setAttribute("aria-label",user ? "You" : "Assistant");
                        if (user) line.className = "tp-mine";
                        log.append(line);
                        log.scrollTop = log.scrollHeight;
                    }
                    root.querySelectorAll("[data-prompt]").forEach(b=>b.onclick=()=>{field.value=b.textContent; field.focus();});
                    get("[data-clear]").onclick=()=>{log.replaceChildren(log.firstElementChild);field.value="";emit("chatclear",{});};
                    get("form").onsubmit=e=>{
                        e.preventDefault();
                        const text=field.value.trim();
                        if (!text) return;
                        append(text,true);
                        field.value="";
                        const reply=get("form").dataset.reply;
                        if (emit("chatrequest",{text}) && reply) append(reply);
                        field.focus();
                    };
                    root.addEventListener("chatreply",e=>{if(typeof e.detail?.text==="string") append(e.detail.text);});
                })();
            "#,
                ))
            </script>
        </section>
    })
}
