use crate::components::flow_canvas::{Renderer, flow_canvas};
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{Child, View, view},
};
use crate::components::topcoat_flow::{Edge, Flow, Node};

#[route(GET "./flow.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(crate::components::topcoat_flow::FLOW_JS))?)
}
#[route(GET "./demo.js")]
async fn demo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("demo.js")))?)
}
#[route(GET "./flow.css")]
async fn css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(crate::components::topcoat_flow::FLOW_CSS))?)
}

fn icon<'a>(cx: &'a Cx, n: &'a Node) -> Child<'a> {
    let (color, d) = match n.id.as_str() {
        "pr" => (
            "#7642bd",
            "M6 8v12 M4 5a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M18 17V9q0-4-4-4h-2m3-3-3 3 3 3 M16 19a2 2 0 1 0 4 0a2 2 0 1 0-4 0",
        ),
        "lint" => ("#2661c8", "M8 6l-6 6 6 6m8-12 6 6-6 6M14 3l-4 18"),
        "test" => (
            "#087b63",
            "M8 3h8m-6 0v6l-6 10q-1 2 2 2h12q3 0 2-2L14 9V3M8 14h8",
        ),
        "build" => (
            "#ae5907",
            "M3 7l9-5 9 5v10l-9 5-9-5zM3 7l9 5 9-5m-9 5v10M7.5 4.5l9 5",
        ),
        "join" => ("#53617a", "M5 3v5q0 5 7 5t7-5V3M12 13v8m-4-4 4 4 4-4"),
        _ => ("#087b63", "M3 11L21 3l-8 18-2-8zM11 13L21 3"),
    };
    Child::new(view! {
        <svg
            style=(format!("color:{color}"))
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linejoin="round"
            stroke-linecap="round"
        >
            <path d=(d)></path>
        </svg>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let embedded = parse_query_params::<std::collections::HashMap<String, String>>(cx)
        .unwrap_or_default()
        .get("embed")
        .is_some_and(|value| value == "1");
    let flow = Flow::new(
        vec![
            Node::new("pr", "Pull request", "Opened on main"),
            Node::new("lint", "Check types", "cargo check"),
            Node::new("test", "Run tests", "cargo test"),
            Node::new("build", "Build site", "Release bundle"),
            Node::new("join", "Merge results", "Wait for all"),
            Node::new("ship", "Deploy preview", "Staging"),
        ],
        ["lint", "test", "build"]
            .into_iter()
            .flat_map(|id| [Edge::new("pr", id), Edge::new(id, "join")])
            .chain([Edge::new("join", "ship")])
            .collect(),
    )?
    .auto_layout();
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>"Topcoat Flow · Workflow editor"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/flow/flow.css">
                <script defer=(true) src="/flow/flow.js"></script>
                <script defer=(true) src="/flow/demo.js"></script>
                if !embedded && (cfg!(feature = "local-catalog") || std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embedded" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a class="brand" href="#">
                                <svg
                                    viewBox="0 0 32 32"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="3"
                                >
                                    <path
                                        d="M6 16H12C18 16 14 7 21 7H26M12 16C18 16 14 25 21 25H26"
                                    ></path>
                                    <circle cx="6" cy="16" r="3"></circle>
                                    <circle cx="26" cy="7" r="3"></circle>
                                    <circle cx="26" cy="25" r="3"></circle>
                                </svg>
                                "Topcoat Flow"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-flow">
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <div class="intro">
                        <div>
                            <p class="kicker">"WORKFLOW EDITOR"</p>
                            <h1>"Preview pipeline"</h1>
                        </div>
                        <div class="actions">
                            <button type="button" id="reset">"Reset"</button>
                            <button type="button" id="run">
                                <svg viewBox="0 0 16 16" fill="currentColor">
                                    <path d="M3 2v12l11-6z"></path>
                                </svg>
                                "Run demo"
                            </button>
                        </div>
                    </div>
                    flow_canvas(
                        label: String::from("Preview pipeline"),
                        flow: flow,
                        render_icon: Some(icon as Renderer)
                    )
                    if !embedded {
                        <div class="docs">
                            <section id="install">
                                <h2>"Install"</h2>
                                <p><a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">"Topcoat Blocks skill (ZIP)"</a>" · Extract into "<code>".agents/skills/"</code>" in your project."</p>
                                <p>
                                    "Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> ", then run this command in your themed Topcoat UI app."
                                </p>
                                <pre>
                                    <code>
                                        "topcoat-blocks add flow_canvas"
                                    </code>
                                </pre>
                                <p>
                                    "Serve FLOW_CSS as a stylesheet and FLOW_JS as a deferred script. See the "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-flow/site/src/flow.rs"
                                    >
                                        "example routes"
                                    </a>
                                    "."
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Build a flow"</h2>
                                <p>
                                    "Create steps with unique IDs. Flow checks each link and rejects cycles before laying out the diagram."
                                </p>
                                <pre>
                                    <code>
                                        "use crate::components::topcoat_flow::{Edge, Flow, Node};\n\nlet flow = Flow::new(\n    vec![Node::new(\"a\", \"Build\", \"cargo build\"),\n         Node::new(\"b\", \"Test\", \"cargo test\")],\n    vec![Edge::new(\"a\", \"b\")],\n)?.auto_layout();"
                                    </code>
                                </pre>
                            </section>
                            <section>
                                <h2>"Render the canvas"</h2>
                                <p>
                                    "Import the installed component and use it inside a Topcoat view."
                                </p>
                                <pre>
                                    <code>
                                        "use crate::components::flow_canvas::flow_canvas;\n\nview! {\n    flow_canvas(label: String::from(\"Pipeline\"), flow: flow)\n}"
                                    </code>
                                </pre>
                                <p>
                                    "Pass read_only: true to keep pan and zoom while disabling edits. Use Node::at(x, y) for manual positions and render_icon for custom Rust icons."
                                </p>
                            </section>
                            <section>
                                <h2>"Handle edits"</h2>
                                <p>
                                    "Connect a right port to a left port. Select a link or step and press Delete to remove it. Each edit emits a flowchange event with the current graph."
                                </p>
                                <pre>
                                    <code>
                                        "document.querySelector('[data-flow]')\n  .addEventListener('flowchange', event => {\n    const { nodes, edges } = event.detail;\n    console.log(nodes, edges);\n  });"
                                    </code>
                                </pre>
                                <p>
                                    "Validate edits with Flow::new before saving. The demo keeps edits in memory and simulates each dependency layer without executing commands."
                                </p>
                            </section>
                        </div>
                    }
                </main>
            </body>
        </html>
    })
}
