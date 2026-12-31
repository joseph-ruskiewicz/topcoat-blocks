use crate::components::open_in_chat::open_in_chat;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full gap-2">
            open_in_chat(
                label: "Continue with",
                open: true,
                prompt: "Review this function.",
                destinations: &[
                    ("Code review", "https://example.org/review?q={prompt}"),
                    ("Assistant", "https://example.org/chat?q={prompt}"),
                ]
            )
            <output class="text-sm"></output>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    root.addEventListener("chatopen", event => {
                        event.preventDefault();
                        root.querySelector("output").textContent = event.detail.label + " · " + event.detail.prompt;
                    });
                })();
            "#,
                ))
            </script>
        </div>
    })
}
