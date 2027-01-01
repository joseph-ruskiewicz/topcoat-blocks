use crate::artifacts_variant_2::example as variant_2;
use crate::artifacts_variant_1::example as variant_1;
use crate::components::artifact_viewer::artifact_viewer;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_artifacts::*;

#[route(GET "./artifacts.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./artifacts.css")]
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
                    "Topcoat Artifacts · Inspect, compare and download versioned text artifacts"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/artifacts/artifacts.css">
                <script defer=(true) src="/artifacts/artifacts.js"></script>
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
                            <a href="/artifacts" class="brand">
                                <span aria-hidden="true">"↗"</span>
                                "Topcoat Artifacts"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-artifacts"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main id="artifacts_default">
                    <h1>"Draft versions"</h1>
                    artifact_viewer(data: sample())
                    if !embedded {
                        <article class="guide">
                            <section id="install">
                                <h2>"Install"</h2>
                                <p>
                                    <a
                                        href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip"
                                    >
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
                                        "topcoat-blocks add artifact_viewer"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_artifacts::CSS as a stylesheet and crate::components::topcoat_artifacts::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-artifacts/site/src/artifacts.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Inspect, compare and download versioned text artifacts."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
                if embedded {
                    <main id="artifacts_variant_1" hidden=(true)>
                        variant_1()
                    </main>
                    <main id="artifacts_variant_2" hidden=(true)>
                        variant_2()
                    </main>
                }
            </body>
        </html>
    })
}

fn sample() -> Artifacts {
    Artifacts::new(
        &[
            ("Draft 1", "New chart types are available."),
            (
                "Draft 2",
                "Explore three new chart types.\nStart with the weekly dashboard.",
            ),
        ],
        1,
    )
    .unwrap()
}
