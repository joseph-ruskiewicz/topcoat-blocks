use topcoat::view::Child;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A collapsible command transcript with duration and exit status.
#[component]
pub async fn agent_terminal(
    cx: &Cx,
    command: &str,
    /// Plain text captured from the command.
    #[default]
    output: &str,
    /// Omit while running. Zero means success.
    #[default]
    exit_code: Option<i32>,
    /// Display duration supplied by the runner, such as 1.4 s.
    #[default]
    duration: &str,
    /// Expand the details initially.
    #[default]
    open: bool,
    /// Optional streaming output after the transcript.
    #[default]
    child: Child<'_>,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    let state = match exit_code {
        None => "Running".to_owned(),
        Some(0) => "Passed · exit 0".to_owned(),
        Some(code) => format!("Failed · exit {code}"),
    };
    Ok(view! {
        <details
            data-slot="agent-terminal"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
            open=(open)
        >
            <summary class="cursor-pointer break-all">
                <code>
                    "$ "
                    (command)
                </code>
                <span class="ml-2 text-xs text-muted-foreground" role="status">
                    (state)
                    " "
                    (duration)
                </span>
            </summary>
            <pre
                role="log"
                aria-label="Command output"
                class="mt-3 max-h-64 overflow-auto rounded-lg bg-muted p-3 text-xs"
            >
                (output)
                (child)
            </pre>
        </details>
    })
}
