use crate::components::markdown_editor::markdown_editor;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_editor::*;

#[route(GET "./editor.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./editor.css")]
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
                <title>"Topcoat Editor · Markdown editing with a Rust preview"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/editor/editor.css">
                <script defer=(true) src="/editor/editor.js"></script>
                if !embedded && (cfg!(feature = "local-catalog") || std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/editor" class="brand">
                                <span aria-hidden="true">"¶"</span>
                                "Topcoat Editor"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-editor"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <p class="notice">
                        "Use sample text. The Rust server renders previews without saving your draft."
                    </p>
                    markdown_editor(
                        label: String::from("Field notes.md"),
                        source: String::from(include_str!("sample.md")),
                        endpoint: String::from("/editor/preview")
                    )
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
                                        "topcoat-blocks add markdown_editor"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_editor::CSS as a stylesheet and crate::components::topcoat_editor::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-editor/site/src/editor.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>"Markdown editing with a Rust preview."</p>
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
#[route(POST "./preview")]
async fn preview(cx: &Cx, source: String) -> Result<Response> {
    let (code, html) = if source.len() > 128 * 1024 {
        (413, String::new())
    } else {
        (200, render(&source))
    };
    Ok(Response::builder()
        .status(code)
        .header("Content-Type", "text/plain; charset=utf-8")
        .header("Cache-Control", "no-store")
        .body(Body::from(html))?)
}
