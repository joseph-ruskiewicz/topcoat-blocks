use super::topcoat_terminal::Terminal;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn terminal_console(
    cx: &Cx,
    title: String,
    terminal: Terminal,
    /// A command switches the console to a read-only execution transcript.
    #[default]
    command: &str,
    /// None means still running.
    #[default]
    exit_code: Option<i32>,
    /// Display duration supplied by the runner, such as 1.4 s.
    #[default]
    duration: &str,
    /// Expand the details initially.
    #[default]
    open: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tcsh" data-limit=(terminal.limit().to_string())>
            if command.is_empty() {
                <div class="tcsh-top">
                    <strong>(title)</strong>
                    <button type="button">"Clear"</button>
                </div>
                <div
                    class="tcsh-log"
                    role="log"
                    aria-label="Terminal output"
                    tabindex="0"
                >
                    (terminal.transcript())
                </div>
                <form>
                    <span aria-hidden="true">"❯"</span>
                    <input
                        aria-label="Command"
                        autocomplete="off"
                        spellcheck="false"
                        autocapitalize="off"
                        placeholder="Enter a command"
                    >
                </form>
            } else {
                <details open=(open)>
                    <summary class="tcsh-top">
                        <span>
                            (title)
                            " · "
                            (command)
                        </span>
                        <span role="status">
                            (exit_code.map_or_else(
                                || "Running".to_owned(),
                                |n| format!("Exit {n}"),
                            ))
                            " "
                            (duration)
                        </span>
                    </summary>
                    <div
                        class="tcsh-log"
                        role="log"
                        aria-label="Command output"
                        tabindex="0"
                    >
                        (terminal.transcript())
                    </div>
                </details>
            }
        </section>
    })
}
