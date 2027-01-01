use crate::report_variant_2::example as variant_2;
use crate::report_variant_1::example as variant_1;
use crate::components::print_report::print_report;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_report::*;

#[route(GET "./report.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./report.css")]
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
                    "Topcoat Report · Build paginated reports with page headers, footers and print layouts"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/report/report.css">
                <script defer=(true) src="/report/report.js"></script>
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
                            <a href="/report" class="brand">
                                <span aria-hidden="true">"≡"</span>
                                "Topcoat Report"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-report"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main id="report_default">
                    <h1>"Monthly statement"</h1>
                    print_report(data: sample())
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
                                        "topcoat-blocks add print_report"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_report::CSS as a stylesheet and crate::components::topcoat_report::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-report/site/src/report.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Build paginated reports with page headers, footers and print layouts."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
                if embedded {
                    <main id="report_variant_1" hidden=(true)>
                        variant_1()
                    </main>
                    <main id="report_variant_2" hidden=(true)>
                        variant_2()
                    </main>
                }
            </body>
        </html>
    })
}

fn sample() -> Report {
    let mut r = Report::new("Channel sales", "Fieldwork · USD · 2026");
    r.per_page = std::num::NonZeroUsize::new(6).unwrap();
    for (i, v) in [
        42300, 39820, 51340, 48790, 56240, 52700, 57890, 60020, 59100, 61400, 72150, 83200,
    ]
    .iter()
    .enumerate()
    {
        r = r.line(&format!("Month {:02}", i + 1), &format!("${v}"))
    }
    r
}
