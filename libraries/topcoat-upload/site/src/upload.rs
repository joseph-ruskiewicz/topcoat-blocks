use crate::components::file_upload::file_upload;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_upload::*;

#[route(GET "./upload.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./upload.css")]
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
                    "Topcoat Upload · Drag and drop uploads with previews and progress"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/upload/upload.css">
                <script defer=(true) src="/upload/upload.js"></script>
                if !embedded && (cfg!(feature = "local-catalog") || std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/upload" class="brand">
                                <span aria-hidden="true">"↑"</span>
                                "Topcoat Upload"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-upload"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    file_upload(
                        title: String::from("File transfer"),
                        policy: policy(),
                        endpoint: String::from("/upload/receive"),
                        sample: true
                    )
                    <p class="notice">
                        "Use sample files. When you choose “Upload files”, the demo server checks the contents and discards them."
                    </p>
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
                                        "topcoat-blocks add file_upload"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_upload::CSS as a stylesheet and crate::components::topcoat_upload::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-upload/site/src/upload.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>"Drag and drop uploads with previews and progress."</p>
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
use topcoat::router::{BodyLimit, request::Bytes};
fn policy() -> Policy {
    Policy::new(
        2 * 1024 * 1024,
        5,
        vec![Format::Png, Format::Jpeg, Format::Pdf, Format::Text],
    )
    .unwrap()
}
#[route(POST "./receive", with(BodyLimit::max(2 * 1024 * 1024)))]
async fn receive(cx: &Cx, bytes: Bytes) -> Result<Response> {
    let (status, msg) = match policy().check(&bytes) {
        Ok(_) => (200, "Accepted"),
        Err(UploadError::TooLarge) => (413, "File too large"),
        Err(_) => (422, "Unsupported or empty file"),
    };
    Ok(Response::builder()
        .status(status)
        .header("Cache-Control", "no-store")
        .header("Content-Type", "text/plain")
        .body(Body::from(msg))?)
}
