use crate::components::file_tree::file_tree;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_tree::*;

#[route(GET "./tree.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./tree.css")]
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
                    "Topcoat Tree · Searchable, editable trees with drag and drop"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/tree/tree.css">
                <script defer=(true) src="/tree/tree.js"></script>
                <link rel="stylesheet" href="/tree/editor.css">
                <script defer=(true) src="/tree/editor.js"></script>
                <script defer=(true) src="/tree/project.js"></script>
                if cfg!(feature = "local-catalog") || std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some() {
                    if embedded {
                        <link rel="stylesheet" href="/dropdowns.css">
                    } else {
                        <script defer=(true) src="/example-tabs.js"></script>
                    }
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/tree" class="brand">
                                <span aria-hidden="true">"↳"</span>
                                "Topcoat Tree"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-tree">
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <div id="tree_default">
                    <div class="project">
                        <h1>"Trail guide"</h1>
                        <p>
                            "Open a sample file to edit it. Reload to discard changes."
                        </p>
                    </div>
                    <div class="workspace">
                        file_tree(label: String::from("Explorer"), tree: sample())
                        markdown_editor(
                            label: String::from("README.md"),
                            source: String::from(README),
                            endpoint: String::from("/tree/preview")
                        )
                    </div>
                    </div>
                    if embedded {
                        <div id="tree_changes" hidden=(true)>tree_changes::example()</div>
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
                                        "topcoat-blocks add file_tree"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_tree::CSS as a stylesheet and crate::components::topcoat_tree::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-tree/site/src/tree.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>"Searchable, editable trees with drag and drop."</p>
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
use crate::components::markdown_editor::markdown_editor;
use crate::components::topcoat_editor::render;
const README: &str = "# Trail guide\n\nA Rust project for tracking routes in the Cascades.\n\n## Getting started\n\n- Run `cargo test` to check distances.\n- Open **src/main.rs** to change the sample trail.\n- Add notes to **docs/routes.md**.\n\n> Leave the trail better than you found it.";
fn sample() -> Tree {
    Tree::new(vec![
        Node::folder(1, None, "src"),
        Node::file(2, Some(1), "main.rs"),
        Node::file(3, Some(1), "distance.rs"),
        Node::folder(4, None, "docs"),
        Node::file(5, Some(4), "routes.md"),
        Node::folder(6, Some(4), "notes"),
        Node::file(7, Some(6), "packing.md"),
        Node::file(8, None, "Cargo.toml"),
        Node::file(9, None, "README.md"),
    ])
    .unwrap()
}
fn text(value: &'static str, mime: &str) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", mime)
        .body(Body::from(value))?)
}
#[route(GET "./editor.js")]
async fn editor_script(cx: &Cx) -> Result<Response> {
    text(crate::components::topcoat_editor::JS, "text/javascript")
}
#[route(GET "./editor.css")]
async fn editor_style(cx: &Cx) -> Result<Response> {
    text(crate::components::topcoat_editor::CSS, "text/css")
}
#[route(GET "./project.js")]
async fn project(cx: &Cx) -> Result<Response> {
    text(include_str!("project.js"), "text/javascript")
}
#[route(GET "./file")]
async fn file(cx: &Cx) -> Result<Response> {
    let q = parse_query_params::<std::collections::HashMap<String, String>>(cx).unwrap_or_default();
    text(
        match q.get("id").map(String::as_str) {
            Some("2") => {
                "mod distance;\n\nfn main() {\n    println!(\"{} km\", distance::km(8.0));\n}"
            }
            Some("3") => {
                "pub fn km(miles: f64) -> f64 {\n    miles * 1.609344\n}\n\n#[test]\nfn zero() { assert_eq!(km(0.0), 0.0); }"
            }
            Some("5") => {
                "# Routes\n\n## Alpine loop\n\nStart early for the best views.\n\n- Distance 8 miles\n- Elevation gain 1,200 feet"
            }
            Some("7") => "# Packing list\n\n- [x] Water\n- [ ] Map\n- [ ] Rain shell",
            Some("8") => {
                "[package]\nname = \"trail-guide\"\nversion = \"0.1.0\"\nedition = \"2024\""
            }
            _ => README,
        },
        "text/plain; charset=utf-8",
    )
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

#[path = "tree_changes.rs"]
mod tree_changes;
