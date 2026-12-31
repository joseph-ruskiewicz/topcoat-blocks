use crate::components::{terminal_console::terminal_console, topcoat_terminal::Terminal};
use topcoat::{
    Result,
    context::Cx,
    view::{Unescaped, View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div>
            terminal_console(
                title: String::from("Build"),
                terminal: Terminal::new(100),
                command: "cargo build",
                open: true
            )
            <button type="button" class="mt-2 rounded-lg border px-3 py-2">"Simulate build"</button>
            <script>(Unescaped::new_unchecked(r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const terminal = root.querySelector(".tcsh");
                    const button = root.querySelector("button");
                    button.onclick = async () => {
                        button.disabled = true;
                        terminal.querySelector("details").open = true;
                        terminal.dispatchEvent(new Event("terminalclear"));
                        terminal.dispatchEvent(new Event("terminalstart"));
                        for (const line of ["Compiling studio", "Linking", "Finished"]) {
                            terminal.dispatchEvent(new CustomEvent("terminalwrite", {detail: line + "\n"}));
                            await new Promise(resolve => setTimeout(resolve, 400));
                        }
                        terminal.dispatchEvent(new CustomEvent("terminalexit", {detail: {code: 0, duration: "1.2 s"}}));
                        button.disabled = false;
                    };
                })();
            "#))</script>
        </div>
    })
}
