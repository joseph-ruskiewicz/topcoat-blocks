use crate::checkout_variant_2::example as variant_2;
use crate::checkout_variant_1::example as variant_1;
use crate::components::checkout_review::checkout_review;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_checkout::*;

#[route(GET "./checkout.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(format!("{JS}\n{}", include_str!("demo.js"))))?)
}
#[route(GET "./checkout.css")]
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
    let items = [("Linen notebook", 2400u32), ("Brass pen", 700)];
    let order = Order {
        subtotal: items.iter().map(|(_, price)| price).sum(),
        shipping: vec![
            ("Standard".into(), 500),
            ("Express".into(), 1200),
            ("Pickup".into(), 0),
        ],
    };
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>
                    "Topcoat Checkout · Review delivery options and preview an order total without processing payments"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/checkout/checkout.css">
                <script defer=(true) src="/checkout/checkout.js"></script>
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
                            <a href="/checkout" class="brand">
                                <span aria-hidden="true">"≡"</span>
                                "Topcoat Checkout"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-checkout"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main id="checkout_default">
                    <h1>"Checkout review"</h1>
                    <section class="stationery-order">
                        <div class="order-details">
                            <div class="receipt">
                                <svg width="36" height="36" viewBox="0 0 36 36" aria-hidden="true">
                                    <circle cx="18" cy="18" r="18" fill="#d8f1e9"/>
                                    <path d="M10 18l5 5 11-11" fill="none" stroke="#07574f" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
                                </svg>
                                <div>
                                    <h2>"Demo order confirmed"</h2>
                                    <span>"Sample receipt #1042"</span>
                                </div>
                            </div>
                            <div class="order-items">
                                <svg class="stationery" viewBox="0 0 112 112" role="img" aria-label="Forest green linen notebook and brass pen">
                                    <rect width="112" height="112" rx="12" fill="#f2ede3"/>
                                    <g transform="rotate(-10 55 56)">
                                        <rect x="20" y="17" width="63" height="85" rx="6" fill="#d6cebd"/>
                                        <rect x="18" y="13" width="63" height="85" rx="5" fill="#143931"/>
                                        <rect x="21" y="88" width="59" height="8" rx="3" fill="#fcf7e8"/>
                                        <rect x="18" y="12" width="63" height="81" rx="5" fill="#275e51"/>
                                        <path d="M25 12v81M71 12v81" stroke="#19463d" stroke-width="3"/>
                                        <path d="M36 36h24M40 40h16" stroke="#e4c690" stroke-width="1.5"/>
                                        <path d="M34 93v10l3-2 3 2V93" fill="#cb7849"/>
                                    </g>
                                    <g transform="rotate(9 93 55)">
                                        <rect x="90" y="19" width="7" height="69" rx="3" fill="#ab7332"/>
                                        <path d="M92 22v63" stroke="#f9db89" stroke-width="2"/>
                                        <path d="M90 86l3.5 10 3.5-10M90 43h7" fill="#97632a" stroke="#694821"/>
                                    </g>
                                </svg>
                                <div>
                                    <h2>"Desk essentials"</h2>
                                    for (name, price) in items {
                                        <div class="amount"><span>(name)</span><span>(money(price))</span></div>
                                    }
                                </div>
                            </div>
                            <div class="fulfillment">
                                <div>
                                    <strong class="destination"></strong>
                                    <address></address>
                                    <div class="arrival"></div>
                                </div>
                                <div>
                                    <div class="amount"><span>"Subtotal"</span><span>(money(order.subtotal))</span></div>
                                    <div class="amount"><span class="method"></span><span class="cost"></span></div>
                                </div>
                            </div>
                        </div>
                        checkout_review(data: order)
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
                                        "topcoat-blocks add checkout_review"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_checkout::CSS as a stylesheet and crate::components::topcoat_checkout::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-checkout/site/src/checkout.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Review delivery options and preview an order total without processing payments."
                                </p>
                                <pre><code>(include_str!("usage.txt"))</code></pre>
                                <p>(include_str!("notes.txt"))</p>
                            </section>
                        </article>
                    }
                </main>
                if embedded {
                    <main id="checkout_variant_1" hidden=(true)>
                        variant_1()
                    </main>
                    <main id="checkout_variant_2" hidden=(true)>
                        variant_2()
                    </main>
                }
            </body>
        </html>
    })
}

fn money(cents: u32) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}
