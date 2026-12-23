use crate::components::topcoat_tabs::*;
use crate::components::{progress::progress, tab_group::tab_group};
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{Child, View, attributes, view},
};

#[route(GET "./tabs.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./tabs.css")]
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
    let data = Tabs::views(vec![
        ("Summary", Child::new(view! {
            <h2>"Launch the fall collection"</h2>
            <p>"2 of 3 samples approved"</p>
            progress(value: 2.0, max: 3.0, attrs: attributes! { aria-label="Sample approvals" })
        })),
        ("Tasks", Child::new(view! {
            <fieldset>
                <legend>"Launch checklist"</legend>
                <label><input type="checkbox" checked=(true)> "Approve samples"</label>
                <label><input type="checkbox" checked=(true)> "Write product descriptions"</label>
                <label><input type="checkbox"> "Finish product photography"</label>
            </fieldset>
        })),
        ("Notes", Child::new(view! {
            <article>
                <h2>"Tuesday review"</h2>
                <p>"Bring the linen samples and compare them with the studio shots."</p>
            </article>
        })),
    ], 0).unwrap();
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>
                    "Topcoat Tabs · Switch accessible panels with arrow keys and Home or End"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/tabs/tabs.css">
                <script defer=(true) src="/tabs/tabs.js"></script>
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
                            <a href="/tabs" class="brand">
                                <span aria-hidden="true">"↗"</span>
                                "Topcoat Tabs"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-tabs">
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <h1>"Project details"</h1>
                    tab_group(data: data)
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
                                        "topcoat-blocks add tab_group\ntopcoat ui add progress"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_tabs::CSS as a stylesheet and crate::components::topcoat_tabs::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-tabs/site/src/tabs.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Switch accessible panels with arrow keys and Home or End."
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

#[tokio::test]
async fn renders_fragments_and_escapes_plain_text() -> Result<()> {
    use topcoat::view::ViewExt;
    let cx = &Cx::new();
    let summary = view! {
        <h2>"Launch checklist"</h2>
        <p>"2 of 3 tasks complete"</p>
    };
    let html = view! { <section>(summary)</section> }
        .single()
        .await?
        .render(cx);
    assert_eq!(
        html,
        "<section><h2>Launch checklist</h2><p>2 of 3 tasks complete</p></section>"
    );

    let text = Tabs::new(&[("Title", "<b>plain</b>")], 0).unwrap();
    let html = view! { tab_group(data: text) }.single().await?.render(cx);
    assert!(html.contains("&lt;b&gt;plain&lt;/b&gt;"));
    Ok(())
}
