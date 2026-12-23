use crate::components::action_popover::action_popover;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_popover::*;

#[route(GET "./popover.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(format!("{JS}\n{}", include_str!("demo.js"))))?)
}
#[route(GET "./popover.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(format!("{CSS}\n{}", include_str!("demo.css"))))?)
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let embedded = parse_query_params::<std::collections::HashMap<String, String>>(cx)
        .unwrap_or_default()
        .get("embed")
        .is_some_and(|v| v == "1");
    let members = [
        ("AM", "Ava Moss"), ("JR", "Jay Reed"), ("SK", "Sam Kim"),
        ("NT", "Nia Tran"), ("JL", "Jo Lane"), ("EC", "Eli Chen"),
        ("AB", "Ali Bell"), ("RS", "Rae Shah"), ("MK", "Mia King"),
        ("LP", "Leo Park"), ("IZ", "Ivy Zhou"), ("OD", "Omar Diaz"),
    ];
    let capacity = 15;
    let usage = format!("{} of {capacity} seats are assigned.", members.len());
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>
                    "Topcoat Popover · Reveal contextual actions in a dismissible nonmodal popup"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/popover/popover.css">
                <script defer=(true) src="/popover/popover.js"></script>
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
                            <a href="/popover" class="brand">
                                <span aria-hidden="true">"≡"</span>
                                "Topcoat Popover"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-popover"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <h1>"Action popover"</h1>
                    <section class="team-plan">
                        action_popover(data: Popover::new("Show details", "Team plan", &usage, "View seats").unwrap())
                        <div class="seat-summary">
                            <div class="seat-heading">
                                <strong>"Seat usage"</strong>
                                <span>(members.len()) " of " (capacity) " assigned"</span>
                            </div>
                            <div class="seat-meter" aria-hidden="true">
                                for i in 0..capacity {
                                    <span class=(if i < members.len() { "assigned" } else { "available" })></span>
                                }
                            </div>
                            <p>(capacity - members.len()) " seats available"</p>
                        </div>
                        <section class="seat-list" hidden=(true) aria-label="Team seats">
                            <div class="seat-heading">
                                <strong>"Team seats"</strong>
                                <button type="button">"Back to overview"</button>
                            </div>
                            <ul>
                                for (initials, name) in members {
                                    <li><span aria-hidden="true">(initials)</span>(name)</li>
                                }
                                for _ in members.len()..capacity {
                                    <li class="available"><span aria-hidden="true">"+"</span>"Available"</li>
                                }
                            </ul>
                        </section>
                        <div class="event-log">
                            <strong>"Event log"</strong>
                            <ol aria-label="Popover events" aria-live="polite" aria-relevant="additions"></ol>
                            <p>"Waiting for a popover action…"</p>
                        </div>
                    </section>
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
                                        "topcoat-blocks add action_popover"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_popover::CSS as a stylesheet and crate::components::topcoat_popover::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-popover/site/src/popover.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Reveal contextual actions in a dismissible nonmodal popup."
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
