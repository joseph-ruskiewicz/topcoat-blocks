use crate::components::form_wizard::form_wizard;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{View, view},
};
use crate::components::topcoat_forms::*;

#[route(GET "./forms.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./forms.css")]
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
                    "Topcoat Forms · Multi-step forms with shared browser and Rust validation"
                </title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/forms/forms.css">
                <script defer=(true) src="/forms/forms.js"></script>
                if cfg!(feature = "local-catalog") || std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some() {
                    if embedded {
                        <link rel="stylesheet" href="/dropdowns.css">
                    } else {
                        <script defer=(true) src="/example-tabs.js"></script>
                    }
                }
            </head>
            <body class=(if embedded { "embed" } else { "" })>
                if !embedded {
                    <header>
                        <nav>
                            <a href="/forms" class="brand">
                                <span aria-hidden="true">"✓"</span>
                                "Topcoat Forms"
                            </a>
                            <a href="#install">"Install"</a>
                            <a href="#api">"API"</a>
                            <a
                                href="https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-forms"
                            >
                                "GitHub"
                            </a>
                        </nav>
                    </header>
                }
                <main>
                    <p class="notice">
                        "Employee onboarding · Use sample details. The server checks your entries without saving them."
                    </p>
                    form_wizard(
                        title: String::from("New employee"),
                        form: schema(),
                        endpoint: String::from("/forms/validate"),
                        documents: true
                    )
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
                                        "topcoat-blocks add form_wizard"
                                    </code>
                                </pre>
                                <p>
                                    "Serve crate::components::topcoat_forms::CSS as a stylesheet and crate::components::topcoat_forms::JS as a deferred script. "
                                    <a
                                        href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-forms/site/src/forms.rs"
                                    >
                                        "View the demo routes"
                                    </a>
                                </p>
                            </section>
                            <section id="api">
                                <h2>"Use the component"</h2>
                                <p>
                                    "Multi-step forms with shared browser and Rust validation."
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
fn schema() -> Form {
    let options = |values: &[&str]| Kind::Choice(values.iter().map(|v| v.to_string()).collect());
    Form::new(vec![
        Step::new(
            "Personal details",
            vec![
                Field::new("name", "Full name", Kind::Text),
                Field::new("email", "Work email", Kind::Email),
                Field::new("alias", "Preferred name", Kind::Text).optional(),
            ],
        ),
        Step::new(
            "Role and location",
            vec![
                Field::new(
                    "team",
                    "Department",
                    options(&["Engineering", "Design", "Operations", "Marketing"]),
                ),
                Field::new("start", "Start date", Kind::Date),
                Field::new("location", "Work location", options(&["Office", "Remote"])),
                Field::new("city", "Home city", Kind::Text).when("location", "Remote"),
            ],
        ),
        Step::new(
            "Contacts",
            vec![Field::new("contact", "Emergency contact email", Kind::Email).repeat(3)],
        ),
    ])
    .unwrap()
}
use topcoat::router::content::Json;
#[route(POST "./validate")]
async fn validate(cx: &Cx, Json(input): Json<Values>) -> Result<Json<Errors>> {
    Ok(Json(schema().validate(&input).err().unwrap_or_default()))
}
