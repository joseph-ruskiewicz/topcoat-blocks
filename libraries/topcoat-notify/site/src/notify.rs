use crate::notify_variant_2::example as variant_2;
use crate::notify_variant_1::example as variant_1;
use crate::components::notification_center::notification_center;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_notify::*;

#[route(GET "./notify.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./notify.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(CSS))?)
}

#[route(GET "./demo.js")]
async fn demo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("demo.js")))?)
}
fn sample() -> Center {
    let mut c = Center::default();
    for (id, title, msg, kind) in [
        (
            "access",
            "Access granted",
            "You can now edit the studio workspace.",
            Kind::Info,
        ),
        (
            "storage",
            "Storage at 85%",
            "Archive old exports to free up space.",
            Kind::Warning,
        ),
        (
            "build",
            "Deployment complete",
            "The latest release is live on production.",
            Kind::Success,
        ),
    ] {
        c.push(Notice::new(id, title, msg, kind)).unwrap()
    }
    c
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
                    "Topcoat Notify · Toasts, progress updates and a notification center"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/notify/notify.css">
                <script defer=(true) src="/notify/notify.js"></script>
                <script defer=(true) src="/notify/demo.js"></script>
                if !embedded && (std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/notify" class="brand">
                                <span aria-hidden="true">"◉"</span>
                                "Topcoat Notify"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-notify"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main id="notify_default">
                    <div class="play">
                        <div class="composer">
                            <small>"PLAYGROUND"</small>
                            <h1>"Notifications"</h1>
                            <p>"Send a toast or track a file export in the inbox."</p>
                            <div>
                                <button type="button">"Success"</button>
                                <button type="button">"Info"</button>
                                <button type="button">"Warning"</button>
                                <button type="button">"Error"</button>
                            </div>
                            <button type="button" id="export">"Start export"</button>
                        </div>
                        notification_center(center: sample())
                    </div>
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
                                        "topcoat-blocks add notification_center"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_notify::CSS as a stylesheet and crate::components::topcoat_notify::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-notify/site/src/notify.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Toasts, progress updates and a notification center."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
                if embedded {
                    <main id="notify_variant_1" hidden=(true)>
                        variant_1()
                    </main>
                    <main id="notify_variant_2" hidden=(true)>
                        variant_2()
                    </main>
                }
            </body>
        </html>
    })
}
