use crate::components::kanban_board::kanban_board;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_kanban::*;

#[route(GET "./kanban.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./kanban.css")]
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
                    "Topcoat Kanban · Project boards with card ordering and work limits"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/kanban/kanban.css">
                <script defer=(true) src="/kanban/kanban.js"></script>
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
                            <a href="/kanban" class="brand">
                                <span aria-hidden="true">"Ⅲ"</span>
                                "Topcoat Kanban"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-kanban"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    kanban_board(title: String::from("Website launch"), board: sample())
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
                                        "topcoat-blocks add kanban_board"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_kanban::CSS as a stylesheet and crate::components::topcoat_kanban::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-kanban/site/src/kanban.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>"Project boards with card ordering and work limits."</p>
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
fn sample() -> Board {
    Board::new(vec![
        Column::new(
            "Backlog",
            vec![
                Card::new(24, "Draft the launch email", "Content", "Maya Lin"),
                Card::new(25, "Review mobile navigation", "Design", "Zoe Park"),
                Card::new(26, "Add social preview images", "Design", "Theo Kim"),
            ],
        ),
        Column::new(
            "In progress",
            vec![
                Card::new(18, "Build the pricing page", "Engineering", "Sam Reed"),
                Card::new(21, "Write API quickstart", "Content", "Maya Lin"),
            ],
        )
        .limit(3),
        Column::new(
            "In review",
            vec![
                Card::new(14, "Check keyboard navigation", "QA", "Alex Chen"),
                Card::new(17, "Update product screenshots", "Design", "Zoe Park"),
            ],
        )
        .limit(2),
        Column::new(
            "Done",
            vec![
                Card::new(11, "Configure preview builds", "Engineering", "Sam Reed"),
                Card::new(12, "Approve launch copy", "Content", "Theo Kim"),
            ],
        ),
    ])
    .unwrap()
}
