use crate::components::{terminal_console::terminal_console, topcoat_terminal::Terminal};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let mut log = Terminal::new(100);
    log.push("error: missing field name");
    Ok(view! {
        terminal_console(
            title: String::from("Check"),
            terminal: log,
            command: "cargo check",
            exit_code: Some(101),
            duration: "0.4 s"
        )
    })
}
