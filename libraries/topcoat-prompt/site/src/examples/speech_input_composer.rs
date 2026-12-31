use crate::components::{
    prompt_input::{prompt_input, prompt_input_submit, prompt_input_toolbar},
    speech_input::speech_input,
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full gap-3">
            prompt_input(
                speech_input(
                    name: "message",
                    sample: "Summarize the last three updates."
                )
                prompt_input_toolbar(
                    <span class="text-xs">"Local demo"</span>
                    prompt_input_submit()
                )
            )
            <output class="break-words text-sm"></output>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    root.querySelector("form").onsubmit = event => {
                        event.preventDefault();
                        const text = new FormData(event.currentTarget).get("message").trim();
                        root.querySelector("output").textContent = text ? "Sent locally · " + text : "Enter a message first.";
                        if (text) event.currentTarget.reset();
                    };
                })();
            "#,
                ))
            </script>
        </div>
    })
}
