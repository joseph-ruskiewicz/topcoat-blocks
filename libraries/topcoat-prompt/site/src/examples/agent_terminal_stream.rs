use crate::components::agent_terminal::agent_terminal;
use topcoat::{
    Result,
    context::Cx,
    view::{Unescaped, View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full gap-3">
            agent_terminal(
                command: "cargo build",
                open: true,
                <span>"Waiting for output"</span>
            )
            <button
                type="button"
                class="justify-self-start rounded-lg border px-3 py-2"
            >
                "Simulate output"
            </button>
            <script>
                (Unescaped::new_unchecked(
                    r#"
        (() => {
            const root = document.currentScript.parentElement;
            const button = root.querySelector("button");
            button.onclick = async () => {
                button.disabled = true;
                root.querySelector("details").open = true;
                const log = root.querySelector("pre");
                const status = root.querySelector("[role=status]");
                log.textContent = "";
                status.textContent = "Running";
                for (const line of ["Checking workspace","Compiling studio","Finished"]) {
                    log.textContent += line + "\n";
                    await new Promise(resolve => setTimeout(resolve, 450));
                }
                status.textContent = "Passed · exit 0 · 1.35 s";
                button.disabled = false;
            };
        })();
    "#,
                ))
            </script>
        </div>
    })
}
