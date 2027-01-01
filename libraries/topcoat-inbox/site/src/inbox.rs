use crate::inbox_variant_2::example as variant_2;
use crate::inbox_variant_1::example as variant_1;
use crate::components::message_inbox::message_inbox;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_inbox::*;

#[route(GET "./inbox.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./inbox.css")]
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
                    "Topcoat Inbox · Search messages, filter unread conversations and archive threads"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/inbox/inbox.css">
                <script defer=(true) src="/inbox/inbox.js"></script>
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
                            <a href="/inbox" class="brand">
                                <span aria-hidden="true">"▦"</span>
                                "Topcoat Inbox"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-inbox"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main id="inbox_default">
                    <h1>"Team inbox"</h1>
                    message_inbox(data: sample())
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
                                        "topcoat-blocks add message_inbox"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_inbox::CSS as a stylesheet and crate::components::topcoat_inbox::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-inbox/site/src/inbox.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Search messages, filter unread conversations and archive threads."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
                if embedded {
                    <main id="inbox_variant_1" hidden=(true)>
                        variant_1()
                    </main>
                    <main id="inbox_variant_2" hidden=(true)>
                        variant_2()
                    </main>
                }
            </body>
        </html>
    })
}

fn sample() -> Inbox {
    Inbox {
        messages: vec![
            (
                "Design review".into(),
                "Can we move the review to Thursday?".into(),
                true,
            ),
            (
                "Weekly report".into(),
                "Traffic is up 8% this week.".into(),
                false,
            ),
            ("Artwork".into(), "Your prints are ready.".into(), true),
        ],
    }
}
