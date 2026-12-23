use crate::components::command_palette::command_palette;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_command::*;

#[route(GET "./command.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./command.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(CSS))?)
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let embedded = parse_query_params::<std::collections::HashMap<String, String>>(cx)
        .unwrap_or_default()
        .get("embed")
        .is_some_and(|v| v == "1");
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>
                    "Topcoat Command · Searchable command palettes with keyboard shortcuts"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/command/command.css">
                <script defer=(true) src="/command/command.js"></script>
                <script defer=(true) src="/command/demo.js"></script>
                if !embedded && (cfg!(feature = "local-catalog") || std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/command" class="brand">
                                <span aria-hidden="true">"⌘"</span>
                                "Topcoat Command"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-command"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <div class="desk">
                        <div class="desk-info">
                            <p>"COMMAND PALETTE"</p>
                            <h1>"Release checklist"</h1>
                            <p>
                                "Try “nwt” for New task, or “dark” to change the theme."
                            </p>
                            <div class="sample">
                                <div>
                                    <strong>"Launch tasks"</strong>
                                    <span class="count"></span>
                                </div>
                                <ul>
                                    <li>
                                        <label>
                                            <input type="checkbox" checked=(true)>
                                            "Review copy"
                                        </label>
                                    </li>
                                    <li>
                                        <label>
                                            <input type="checkbox">
                                            "Check mobile layout"
                                        </label>
                                    </li>
                                    <li>
                                        <label>
                                            <input type="checkbox">
                                            "Publish release notes"
                                        </label>
                                    </li>
                                </ul>
                                <form hidden=(true)>
                                    <input
                                        aria-label="Task name"
                                        maxlength="70"
                                        required=(true)
                                        placeholder="Task name"
                                    >
                                    <button>"Add"</button>
                                </form>
                                <p role="status">
                                    "Choose a command to update this list."
                                </p>
                            </div>
                        </div>
                        command_palette(
                            label: String::from("Commands"),
                            palette: sample(),
                            expanded: true
                        )
                    </div>
                    if !embedded {
                        <article class="guide">
                            <section id="install">
                                <h2>"Install"</h2>
                                <p><a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">"Topcoat Blocks skill (ZIP)"</a>" · Extract into "<code>".agents/skills/"</code>" in your project."</p>
                                <p>
                                    "Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> ", then run this command in your Topcoat UI app."
                                </p>
                                <pre>
                                    <code>
                                        "topcoat-blocks add command_palette"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_command::CSS as a stylesheet and crate::components::topcoat_command::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-command/site/src/command.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Searchable command palettes with keyboard shortcuts."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
            </body>
        </html>
    })
}
fn sample() -> Palette {
    Palette::new(vec![
        Command::new("new", "New task", "Tasks")
            .keywords("create add todo")
            .shortcut('n'),
        Command::new("next", "Complete next task", "Tasks")
            .keywords("check done finish")
            .shortcut('d'),
        Command::new("undo", "Undo last change", "History")
            .keywords("restore revert")
            .shortcut('u'),
        Command::new("theme", "Toggle dark mode", "View")
            .keywords("theme light appearance")
            .shortcut('m'),
        Command::new("filter", "Toggle completed tasks", "View").keywords("hide show filter"),
        Command::new("sort", "Sort by name", "Tasks").keywords("alphabetical order"),
        Command::new("export", "Download checklist", "File").keywords("save export markdown"),
        Command::new("reset", "Reset sample", "History").keywords("start over"),
    ])
    .unwrap()
}
#[route(GET "./demo.js")]
async fn demo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("demo.js")))?)
}
