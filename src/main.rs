#[allow(dead_code)]
mod components;
mod data;
mod examples;
mod grid;
mod repositories;
mod site_controls;
#[cfg(feature = "local")]
mod local;
#[cfg(feature = "local")]
#[path = "../templates/team-workspace/site/src/relay.rs"]
mod relay;
use components::{
    area_chart::area_chart,
    bar_chart::bar_chart,
    chart::ChartSeries,
    code_block::code_block,
    conversation::{conversation, conversation_content},
    line_chart::line_chart,
    message::{MessageRole, message, message_content},
    prompt_input::{
        prompt_input, prompt_input_submit, prompt_input_textarea, prompt_input_toolbar,
        prompt_input_tools,
    },
};
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    router::{Body, RouterBuilderDiscoverExt, module_router, page, response::Response, route},
    runtime::RuntimeLayer,
    tailwind,
    view::{View, attributes, component, view},
};
use crate::components::topcoat_graph::Curve;

#[tokio::main]
async fn main() {
    #[cfg(feature = "local")]
    if std::env::var_os("TOPCOAT_EXPORT").is_none() {
        return local::serve().await;
    }
    let router = site(AssetBundle::load().unwrap());
    if let Some(path) = std::env::var_os("TOPCOAT_FONT_MANIFEST") {
        // The combined router knows the distinct hashed stylesheets of every demo.
        let fonts = router
            .routes()
            .map(|route| route.path().as_str())
            .filter(|path| path.starts_with("/_topcoat/fonts/") && path.ends_with(".css"))
            .collect::<Vec<_>>();
        std::fs::write(path, fonts.join("\n") + "\n").unwrap();
    }
    topcoat::start(router).await.unwrap();
}

fn site(assets: AssetBundle) -> topcoat::router::Router {
    module_router!()
        .assets(assets)
        .discover()
        .layer(RuntimeLayer::new())
        .build()
}

#[component]
async fn comparison(cx: &Cx, index: usize) -> Result<impl View> {
    let (name, question, now, then) = data::SAMPLES[index];
    let series = move || {
        vec![
            ChartSeries::new("This month", now.map(f64::from)),
            ChartSeries::new("Last month", then.map(f64::from)),
        ]
    };
    let days = || (1..=30).map(|day| day.to_string()).collect::<Vec<String>>();
    let a = now.iter().sum::<u32>();
    let b = then.iter().sum::<u32>();
    let change = (100. * (a as f64 / b as f64 - 1.)).round() as i32;
    let direction = if change > 0 { "rose" } else { "fell" };
    let summary = format!(
        "{name} {direction} {}%, from {b} to {a} in the first 30 days.",
        change.abs()
    );
    Ok(view! {
        <div class="dataset" data-question=(question) data-summary=(&summary) data-name=(name) hidden=(index!=0)>
            <div class="area">
                area_chart(label:name,category_header:"Day",categories:days(),series:series(),curve:Curve::Smooth,legend:true,label_every:5,attrs:attributes!{class="aspect-auto h-60"})
            </div>
            <div class="bar" hidden=(true)>
                bar_chart(label:name,category_header:"Day",categories:days(),series:series(),legend:true,label_every:5,attrs:attributes!{class="aspect-auto h-60"})
            </div>
            <div class="line" hidden=(true)>
                line_chart(label:name,category_header:"Day",categories:days(),series:series(),curve:Curve::Smooth,legend:true,label_every:5,attrs:attributes!{class="aspect-auto h-60"})
            </div>
        </div>
    })
}
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let builtins = include_str!("../libraries/topcoat-foundations/site/components.toml")
        .lines()
        .filter_map(|line| line.strip_prefix("[registries.topcoat.components.")?.strip_suffix(']'))
        .filter(|name| !name.contains('.'))
        .collect::<Vec<_>>()
        .join(" ");
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
        <head>
            <meta charset="utf-8">
            <meta name="viewport" content="width=device-width,initial-scale=1">
            <title>"Topcoat Blocks · UI components for Topcoat"</title>
            <link rel="icon" href="/favicon.ico" sizes="16x16 32x32 48x48 64x64">
            <link rel="icon" type="image/svg+xml" sizes="any" href="/mark.svg">
            <link rel="apple-touch-icon" sizes="180x180" href="/apple-touch-icon.png">
            <link rel="stylesheet" href=(tailwind::stylesheet!())>
            <link rel="stylesheet" href="/style.css">
            <link rel="stylesheet" href="/catalog.css">
            <link rel="stylesheet" href="/explorer.css">
            <script defer=(true) src="/registry.js"></script>
            <script defer=(true) src="/code-block.js"></script>
            <script defer=(true) src="/catalog.js"></script>
            topcoat::runtime::script()
            <script defer=(true) src="/demo.js"></script>
            <script defer=(true) src="/example-tabs.js"></script>
        </head>
        <body>
        <header><nav>
            <a class="brand" href="/"><img src="/mark.svg" width="33" alt="">"Topcoat Blocks"</a>
            <a data-page="components" href="/components">"Components"</a>
            <a data-page="templates" href="/templates">"Templates"</a>
            <a data-page="docs" href="/docs/start">"Docs"</a>
            <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks">"GitHub ↗"</a>
            <button id="theme" aria-label="Dark mode" aria-pressed="false">icon(data:iconify_icon!("lucide:moon"))</button>
        </nav></header>
        <main id="home">
        <div id="catalog" data-builtins=(&builtins)>
            <div class="directory">
                <aside aria-label="Filter components">
                    <label class="catalog-search">
                        icon(data:iconify_icon!("lucide:search"))
                        <input id="find" type="search" autocomplete="off" aria-label="Search components and templates" placeholder="Search…">
                        <kbd>"⌘ K"</kbd>
                    </label>
                    for (key, glyph, label) in [
                        ("all", iconify_icon!("lucide:layout-grid"), "All components"),
                        ("foundations", iconify_icon!("lucide:layers"), "Foundations"),
                        ("forms", iconify_icon!("lucide:text-cursor-input"), "Forms & inputs"),
                        ("navigation", iconify_icon!("lucide:compass"), "Navigation"),
                        ("data", iconify_icon!("lucide:table-2"), "Data display"),
                        ("charts", iconify_icon!("lucide:chart-no-axes-combined"), "Charts & analytics"),
                        ("layout", iconify_icon!("lucide:panels-top-left"), "Layout"),
                        ("feedback", iconify_icon!("lucide:bell"), "Feedback"),
                        ("editors", iconify_icon!("lucide:pencil-ruler"), "Editors & media"),
                        ("ai", iconify_icon!("lucide:message-square"), "AI & conversation"),
                        ("commerce", iconify_icon!("lucide:shopping-bag"), "Commerce"),
                        ("collaboration", iconify_icon!("lucide:users"), "Collaboration"),
                        ("templates", iconify_icon!("lucide:panels-top-left"), "Templates"),
                    ] {
                        <button data-category=(key) aria-pressed=(if key=="all" {"true"} else {"false"})>
                            icon(data:glyph) (label)
                        </button>
                        if key=="all" {
                            <button id="favorites" aria-pressed="false">icon(data:iconify_icon!("lucide:star")) "Favorites"</button>
                        }
                    }
                </aside>
                <div class="workbench">
                    <div class="catalog-head">
                        <h1 tabindex="-1">"UI components for Topcoat"</h1>
                        <div id="start">
                            <details id="cli">
                                <summary>icon(data:iconify_icon!("lucide:terminal")) "Install CLI"</summary>
                                <div class="setup-body">
                                    <p>
                                        "Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a>
                                        " once."
                                    </p>
                                    code_block(
                                        language: Some("sh"),
                                        code: "cargo install topcoat-blocks-cli --locked",
                                    )
                                    <p>"Copy a component’s install command and run it in your Topcoat app. Use " <code>"topcoat-blocks add input"</code> " for customized Input. Unmodified controls use " <code>"topcoat ui add"</code> "."</p>
                                </div>
                            </details>
                            <details class="skills">
                                <summary>icon(data:iconify_icon!("lucide:sparkles")) "Install agent skill"</summary>
                                <div class="setup-body">
                                    <p>"Install all 66 guides once for Codex, Claude Code and Antigravity CLI (agy)."</p>
                                    <p>"The global installer links Claude Code to the shared skill. Choose a single client to install only in the current project."</p>
                                    <p>"With CLI 0.1.10 or later, run " <code>"topcoat-blocks upgrade"</code> " to upgrade the CLI and refresh the shared skill. Local edits are preserved."</p>
                                    <div class="skill-command" data-skill="topcoat-blocks">
                                        #[key(client)]
                                        for (client, command) in site_controls::CLIENTS.iter().map(|&(client, _)| {
                                            (client, format!("curl -fsSL https://topcoat-blocks.dev/install.sh | sh -s -- {client}"))
                                        }) {
                                            code_block(
                                                language: Some("sh"),
                                                code: &command,
                                                attrs: attributes! {
                                                    data-client=(client)
                                                    hidden=(client != "--global")
                                                },
                                            )
                                        }
                                    </div>
                                    <div class="skill-actions">
                                        <a href="/install.sh">"Inspect installer"</a>
                                        <a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">"Download the skill (ZIP)"</a>
                                    </div>
                                </div>
                            </details>
                        </div>
                    </div>
                    <div id="reader" hidden=(true)></div>
                    <div class="results">
                        <div class="catalog-info">
                            <h2 aria-live="polite"></h2>
                            <a id="more" href="/topcoat-blocks">"Build install command" icon(data:iconify_icon!("lucide:arrow-up-right"))</a>
                        </div>
                        <div id="cards"></div>
                        <button id="back-to-top" type="button" inert="" aria-label="Back to top" title="Back to top">
                            icon(data:iconify_icon!("lucide:arrow-up"))
                        </button>
                        <div id="no-match" hidden=(true)><p>"No matches in this category."</p><button>"Show all components"</button></div>
                    </div>
                    <a class="see-examples" href="#examples">"Browse interactive examples"</a>
                </div>
            </div>
        </div>
        <details class="sources">
            <summary>"Component source and demos"</summary>
            <div class="repos">
                for &(package, url) in repositories::LINKS {
                    <div>
                        <span>(package)</span>
                        <a href=(url) aria-label=(format!("{package} on GitHub"))>"GitHub ↗"</a>
                        <a href=(format!("/{}", package.trim_start_matches("topcoat-"))) aria-label=(format!("{package} demo"))>"Demo ↗"</a>
                    </div>
                }
            </div>
        </details>
        <section class="demo" id="prompt">
            <div class="tools"><span><i></i>"topcoat-prompt"</span><a href="/code/prompt.html" target="_blank" rel="noopener">"View code ↗"</a>
            <button id="play">icon(data:iconify_icon!("lucide:rotate-ccw")) "Replay"</button></div>
            <div class="thread">
                conversation(conversation_content(
                    message(role:MessageRole::User,message_content(<span id="question">(data::SAMPLES[0].1)</span>))
                    message(role:MessageRole::Assistant,message_content(
                        <div class="reply">
                            icon(data:iconify_icon!("lucide:asterisk"))
                            <div><p id="answer"></p>
                            <div class="graph" id="graph">
                            <div class="graphHead"><strong>"topcoat-graph"</strong>
                                <div class="toggle">
                                <button aria-label="Area chart" aria-pressed="true">icon(data:iconify_icon!("lucide:chart-area"))</button>
                                <button aria-label="Bar chart" aria-pressed="false">icon(data:iconify_icon!("lucide:chart-column"))</button>
                                <button aria-label="Line chart" aria-pressed="false">icon(data:iconify_icon!("lucide:chart-line"))</button>
                                </div>
                            </div>
                            <p id="metric">"Daily downloads"</p>
                            comparison(index:0)
                            comparison(index:1)
                            comparison(index:2)
                            </div></div>
                        </div>
                    ))
                ))
                <div class="prompts">
                    for (name,_,_,_) in data::SAMPLES {
                        <button type="button">(name)</button>
                    }
                </div>
                prompt_input(
                    prompt_input_textarea(attrs:attributes!{placeholder="Ask about downloads, signups or API errors…" aria-label="Ask about sample data" maxlength="240"})
                    prompt_input_toolbar(
                        prompt_input_tools(<span class="hint">"Local demo · Try “Show signups as bars”"</span>)
                        prompt_input_submit()
                    )
                )
            </div>
        </section>
        grid::daily_metrics()
        examples::gallery()
        </main>
        <footer>"Topcoat Blocks · MIT license"<span>"Demo uses simulated data"</span></footer>
        </body></html>
    })
}

#[route(GET "./demo.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("../static/demo.js")))?)
}

#[route(GET "./style.css")]
async fn style(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(include_str!("../static/style.css")))?)
}

#[route(GET "./dropdowns.css")]
async fn dropdowns(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(include_str!("../static/dropdowns.css")))?)
}

#[route(GET "./apple-touch-icon.png")]
async fn touch_icon(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "image/png")
        .body(Body::from(&include_bytes!("../static/apple-touch-icon.png")[..]))?)
}

#[route(GET "./favicon.ico")]
async fn favicon(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "image/x-icon")
        .body(Body::from(&include_bytes!("../static/favicon.ico")[..]))?)
}

#[route(GET "./mark.svg")]
async fn logo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "image/svg+xml")
        .body(Body::from(include_str!("../static/mark.svg")))?)
}

#[route(GET "./code-block.js")]
async fn code_script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(site_controls::code_script(cx).await?))?)
}

#[route(GET "./example-tabs.js")]
async fn example_tabs(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(site_controls::examples(cx).await?))?)
}

#[route(GET "./docs")]
async fn docs(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/html; charset=utf-8")
        .body(Body::from(site_controls::docs(cx).await?))?)
}

#[route(GET "./topcoat-blocks")]
async fn installer(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/html; charset=utf-8")
        .body(Body::from(site_controls::installer(cx).await?))?)
}

#[route(GET "./catalog.css")]
async fn catalog_css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(include_str!("../static/catalog.css")))?)
}

#[route(GET "./registry.js")]
async fn registry_js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("../static/registry.js")))?)
}

#[route(GET "./catalog.js")]
async fn catalog_js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("../static/catalog.js")))?)
}

#[route(GET "./explorer.css")]
async fn explorer_css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(include_str!("../static/explorer.css")))?)
}
