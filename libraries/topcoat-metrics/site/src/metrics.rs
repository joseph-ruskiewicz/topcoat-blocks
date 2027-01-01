use crate::metrics_variant_2::example as variant_2;
use crate::metrics_variant_1::example as variant_1;
use crate::components::metric_strip::metric_strip;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_metrics::*;

#[route(GET "./metrics.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./metrics.css")]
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
                    "Topcoat Metrics · Compare KPI trends, targets and changes across reporting periods"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/metrics/metrics.css">
                <script defer=(true) src="/metrics/metrics.js"></script>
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
                            <a href="/metrics" class="brand">
                                <span aria-hidden="true">"↗"</span>
                                "Topcoat Metrics"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-metrics"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main id="metrics_default">
                    <h1>"Trading overview"</h1>
                    metric_strip(data: sample())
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
                                        "topcoat-blocks add metric_strip"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_metrics::CSS as a stylesheet and crate::components::topcoat_metrics::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-metrics/site/src/metrics.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Compare KPI trends, targets and changes across reporting periods."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
                if embedded {
                    <main id="metrics_variant_1" hidden=(true)>
                        variant_1()
                    </main>
                    <main id="metrics_variant_2" hidden=(true)>
                        variant_2()
                    </main>
                }
            </body>
        </html>
    })
}

fn sample() -> Metrics {
    Metrics(vec![
        Metric::new(
            "Revenue · USD",
            vec![
                1720, 1580, 2100, 2330, 2040, 2670, 2410, 2820, 2710, 3220, 2850, 3490,
            ],
            3000,
        ),
        Metric::new(
            "Orders",
            vec![83, 65, 78, 91, 83, 86, 89, 105, 95, 97, 90, 85],
            100,
        ),
        Metric::new(
            "New accounts",
            vec![22, 18, 27, 29, 24, 35, 29, 42, 30, 38, 42, 51],
            45,
        ),
    ])
}
