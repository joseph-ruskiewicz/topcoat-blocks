use crate::agent_variant_2::example as variant_2;
use crate::agent_variant_1::example as variant_1;
use crate::components::agent_run::agent_run;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_agent::*;

#[route(GET "./agent.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(format!("{JS}\n{}", include_str!("demo.js"))))?)
}
#[route(GET "./agent.css")]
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
                    "Topcoat Agent · Track task progress with pause, resume and cancellation controls"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/agent/agent.css">
                <script defer=(true) src="/agent/agent.js"></script>
                if !embedded
                    && (std::env::var_os("RUST_BLOCKS_EXPORT").is_some()
                            || std::env::var_os("VERCEL_IPC_PATH").is_some()
                            || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/agent" class="brand">
                                <span aria-hidden="true">"▦"</span>
                                "Topcoat Agent"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-agent"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main id="agent_default">
                    <h1>"Run monitor"</h1>
                    agent_run(data: sample())
                    if !embedded {
                        <article class="guide">
                            <section id="install">
                                <h2>"Install"</h2>
                                <p>
                                    <a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">
                                        "Topcoat Blocks skill (ZIP)"
                                    </a>
                                    " · Extract into "
                                    <code>".agents/skills/"</code>
                                    " in your project."
                                </p>
                                <p>
                                    "Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> ", then run this command in your Topcoat UI app."
                                </p>
                                <pre>
                                    <code>
                                        "topcoat-blocks add agent_run"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_agent::CSS as a stylesheet and crate::components::topcoat_agent::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-agent/site/src/agent.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Track task progress with pause, resume and cancellation controls."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
                if embedded {
                    <main id="agent_variant_1" hidden=(true)>
                        variant_1()
                    </main>
                    <main id="agent_variant_2" hidden=(true)>
                        variant_2()
                    </main>
                }
            </body>
        </html>
    })
}

fn sample() -> AgentRun {
    AgentRun::new(&[
        "Read project notes",
        "Group action items",
        "Draft a weekly update",
    ])
}
