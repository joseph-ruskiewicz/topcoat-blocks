use crate::components::{terminal_console::terminal_console, topcoat_terminal::Terminal};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let mut log = Terminal::new(100);
    log.push("Running tests…");
    log.push("16 passed");
    Ok(view! {
        terminal_console(
            title: String::from("Tests"),
            terminal: log,
            command: "cargo test",
            exit_code: Some(0),
            duration: "2.4 s",
            open: true
        )
    })
}
