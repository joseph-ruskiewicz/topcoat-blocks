use crate::components::terminal_console::terminal_console;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_terminal::*;

#[route(GET "./terminal.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./terminal.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(CSS))?)
}

#[route(GET "./demo.js")]
async fn demo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("demo.js")))?)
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
                    "Topcoat Terminal · Streaming ANSI output and command history for browser terminals"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/terminal/terminal.css">
                <script defer=(true) src="/terminal/terminal.js"></script>
                if !embedded
                    && (std::env::var_os("RUST_BLOCKS_EXPORT").is_some()
                            || std::env::var_os("VERCEL_IPC_PATH").is_some()
                            || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
                <script defer=(true) src="/terminal/demo.js"></script>
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/terminal" class="brand">
                                <span aria-hidden="true">">_"</span>
                                "Topcoat Terminal"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-terminal"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <div id="terminal_default">
                    <h1>"Terminal"</h1>
                    <div class="examples">
                        "Try a simulated command"
                        for cmd in ["help", "ls", "colors", "build"] {
                            <button type="button">(cmd)</button>
                        }
                    </div>
                    terminal_console(
                        title: String::from("studio / workspace"),
                        terminal: sample()
                    )
                    </div>
                    if embedded {
                        <div id="terminal_success" hidden=(true)>terminal_success::example()</div>
                        <div id="terminal_failure" hidden=(true)>terminal_failure::example()</div>
                        <div id="terminal_stream" hidden=(true)>terminal_stream::example()</div>
                    }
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
                                        "topcoat-blocks add terminal_console"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_terminal::CSS as a stylesheet and crate::components::topcoat_terminal::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-terminal/site/src/terminal.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Streaming ANSI output and command history for browser terminals."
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

fn sample() -> Terminal {
    let mut t = Terminal::new(500);
    t.push("\x1b[32mStudio console\x1b[0m   /   local simulation\n\n❯ ls\nCargo.toml   README.md   src/\n\n❯ build\n\x1b[36mChecking\x1b[0m  workspace\n\x1b[32mFinished\x1b[0m  3 tasks complete\n");
    t
}

#[path = "terminal_success.rs"]
mod terminal_success;

#[path = "terminal_failure.rs"]
mod terminal_failure;

#[path = "terminal_stream.rs"]
mod terminal_stream;
