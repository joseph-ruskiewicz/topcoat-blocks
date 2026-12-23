// The topcoat-prompt docs site, built with Topcoat and the topcoat-prompt components.

// Installed with `topcoat-blocks add topcoat-prompt`, which also pulled in
// the built-in components they use, plus the built-in sheet for the mobile menu. Like
// any vendored library, not every item is used by this app.
#[allow(dead_code)]
mod components;

mod api;
mod blocks;
mod catalog;
mod docs;
mod examples;
mod full;
mod hosting;
mod live;
mod shell;
mod showcase;

use components::button::{ButtonSize, ButtonVariant, button_variants};
use topcoat::{
    Result,
    asset::{AssetBundle, AssetConfig, RouterBuilderAssetExt},
    context::Cx,
    cookie::CookieLayer,
    font::fontsource::fontsource_font,
    icon::{icon, iconify::iconify_icon},
    router::{
        Body, LayerFn, Router, RouterBuilderDiscoverExt, Slot, layout, module_router, page,
        request::uri, response::Response, route,
    },
    runtime::{RuntimeLayer, link, signal},
    session::SessionTokenStore,
    tailwind,
    view::{View, attributes, view},
};

use crate::{
    examples::chat_app::Chat,
    live::{
        api::{Endpoint, Endpoints},
        chat::Demo,
        cookie::StrictSessionCookie,
        provider::Provider,
    },
};

/// Where the GitHub links point. A placeholder until the repository is public.
pub const GITHUB_URL: &str = "https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-prompt";

#[tokio::main]
async fn main() {
    let demo = Demo::new(endpoints().await);
    let assets = AssetBundle::load().unwrap();
    if hosting::mounted() {
        let assets = if cfg!(debug_assertions) {
            AssetConfig::from(assets)
        } else {
            AssetConfig::hosted_at("/_topcoat/assets", assets)
        };
        hosting::run(demo, assets).await.unwrap();
        return;
    }
    topcoat::start(router(demo, assets)).await.unwrap();
}

/// Where the real-model demo sends requests: each provider's production API. A
/// debug build started with `DEMO_FAKE_API=1` answers from a local fake instead, and
/// one started with `DEMO_ANTHROPIC_BASE_URL` or `DEMO_OPENAI_BASE_URL` uses that URL
/// for that provider; release builds ignore all three.
async fn endpoints() -> Endpoints {
    #[cfg(debug_assertions)]
    if std::env::var_os("DEMO_FAKE_API").is_some() {
        let fake = live::fake::FakeApi::start().await.unwrap();
        return Endpoints {
            anthropic: Endpoint::local(fake.url()),
            openai: Endpoint::local(fake.url()),
        };
    }
    Endpoints {
        anthropic: Endpoint::from_env(Provider::Anthropic),
        openai: Endpoint::from_env(Provider::OpenAi),
    }
}

/// The application's routes and services.
fn router(demo: Demo, assets: impl Into<AssetConfig>) -> Router {
    build_router(demo, assets.into(), None)
}

fn build_router(
    demo: Demo,
    assets: AssetConfig,
    connection: Option<std::sync::Arc<hosting::Connection>>,
) -> Router {
    module_router!()
        .with(connection)
        .assets(assets)
        .with(Chat::default())
        .with(demo)
        .with(SessionTokenStore::new(StrictSessionCookie))
        .discover()
        .layer(RuntimeLayer::new())
        .layer(CookieLayer::new())
        .layer(LayerFn::new(None::<&str>, |cx, body, next| {
            Box::pin(async move {
                let mut response = next.run(cx, body).await?;
                // Topcoat forwards NDJSON frames over the render socket. A procedure
                // returns a single JSON value, which is also one valid frame.
                if topcoat::runtime::connected_untracked(cx)
                    && uri(cx).path().starts_with("/_topcoat/runtime/procedures/")
                    && response.status().is_success()
                {
                    response
                        .headers_mut()
                        .insert("content-type", "application/x-ndjson".parse().unwrap());
                }
                Ok(response)
            })
        }))
        .build()
}

#[route(GET "./chat.js")]
async fn chat_script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("chat.js")))?)
}

const SOCIAL_ALT: &str = "Build AI chat in Rust with topcoat-prompt. A sample chat shows a completed tool call and a chart comparing response times with and without caching.";

/// Only use public catalog copy in previews, including on session-specific pages.
fn share_copy(path: &str) -> (&'static str, &'static str) {
    const SUMMARY: &str = "Install 28 editable Rust components for Topcoat, including streaming Markdown, tool calls, prompt inputs and response branching.";
    if let Some(doc) = path.strip_prefix("/docs/").and_then(catalog::component) {
        return (doc.title, doc.description);
    }
    if let Some(block) = path.strip_prefix("/full/").and_then(catalog::block) {
        let example = &block.example;
        return (
            example.title,
            if example.description.is_empty() {
                SUMMARY
            } else {
                example.description
            },
        );
    }
    match path {
        "/showcase" => (
            "Watch a Rust chat app in 40 seconds",
            "Watch a scripted chat stream Rust code, call a tool, plot sample data and switch between answers. No API key needed.",
        ),
        "/docs/installation" => (
            "Installation",
            "Set up your Topcoat theme, stage Lucide icons and install your first chat components in Rust.",
        ),
        "/docs/introduction" => ("Introduction", SUMMARY),
        "/blocks" => (
            "Chat examples",
            "Explore working Topcoat examples with Rust source, from a prompt input to a full streaming chat app.",
        ),
        "/full/live" => (
            "Live model demo",
            "Try streaming replies and tool calls using your own Anthropic or OpenAI API key. Your provider bills your account.",
        ),
        _ => ("AI chat components for Rust", SUMMARY),
    }
}

#[route(GET "./social.png")]
async fn social_image(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "image/png")
        .header("Cache-Control", "public, max-age=3600")
        .body(Body::from(include_bytes!("../social.png").as_slice()))?)
}

/// The showcase and full-page demos use the whole window. Other pages use the docs shell.
#[layout]
async fn layout(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    // Runtime links keep signals the pages share, so the theme survives navigation. A
    // full load starts from the theme cookie, light when there is none.
    let saved = shell::dark_from_cookie(cx);
    let dark = signal(cx, || saved);
    let path = uri(cx).path().to_owned();
    let (heading, description) = share_copy(&path);
    let title = format!("{heading} | topcoat-prompt");
    let origin = hosting::PUBLIC;
    let canonical = if path == "/" {
        origin.to_owned()
    } else {
        format!("{origin}{path}")
    };
    let image = format!("{origin}/social.png");
    let full = path.starts_with("/full/") || path == "/showcase";

    Ok(view! {
        <!DOCTYPE html>
        <html
            lang="en"
            :class=$(if dark.get() { "dark" } else { "" })
            :style=$(if dark.get() {
                "color-scheme: dark"
            } else {
                "color-scheme: light"
            })
        >
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>(&title)</title>
                <meta name="description" content=(description)>
                <link rel="canonical" href=(&canonical)>
                <meta property="og:type" content="website">
                <meta property="og:site_name" content="topcoat-prompt">
                <meta property="og:url" content=(&canonical)>
                <meta property="og:title" content=(&title)>
                <meta property="og:description" content=(description)>
                <meta property="og:image" content=(&image)>
                <meta property="og:image:type" content="image/png">
                <meta property="og:image:width" content="1200">
                <meta property="og:image:height" content="630">
                <meta property="og:image:alt" content=(SOCIAL_ALT)>
                <meta name="twitter:card" content="summary_large_image">
                <meta name="twitter:title" content=(&title)>
                <meta name="twitter:description" content=(description)>
                <meta name="twitter:image" content=(&image)>
                <meta name="twitter:image:alt" content=(SOCIAL_ALT)>
                topcoat::dev::script()
                if full && hosting::mounted() {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
                if hosting::mounted()
                    && matches!(path.as_str(), "/full/live" | "/full/chat-app") {
                    <script src="/prompt/chat.js"></script>
                }
                topcoat::runtime::script()
                topcoat::font::link(font: fontsource_font!(GEIST, host: Asset))
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
            </head>
            // The body's colors and font come from the theme's base layer.
            <body class="antialiased">
                if full {
                    <main class="flex h-dvh flex-col">(slot)</main>
                } else {
                    shell::shell(path: &path, dark: dark, (slot))
                }
            </body>
        </html>
    })
}

/// The home page: what topcoat-prompt is, and a live composer with its code.
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let example = &catalog::HOME_EXAMPLE;

    Ok(view! {
        <div class="flex flex-col gap-10">
            <div class="flex flex-col gap-5">
                <h1 class="text-3xl leading-9 font-[450] tracking-tight text-balance">
                    "Chat interface components for Topcoat."
                    <br>
                    <span class="text-muted-foreground">
                        "Accessible, server-rendered building blocks for AI apps in Rust."
                    </span>
                </h1>
                <div class="flex flex-wrap items-center gap-3">
                    link(
                        href: hosting::url("/docs/introduction"),
                        attrs: attributes! {
                            class=(button_variants(
                                ButtonVariant::Primary,
                                ButtonSize::Md,
                            ))
                        },
                        "Get Started"
                    )
                    <a
                        href=(hosting::url("/showcase"))
                        class=(button_variants(ButtonVariant::Outline, ButtonSize::Md))
                    >
                        icon(data: iconify_icon!("lucide:play"))
                        "Watch the demo"
                    </a>
                    <a
                        href=(GITHUB_URL)
                        class=(button_variants(ButtonVariant::Outline, ButtonSize::Md))
                    >
                        icon(data: iconify_icon!("lucide:github"))
                        "GitHub"
                    </a>
                </div>
            </div>
            shell::example_section(example: example, wide: true)
            shell::pager(path: "/")
        </div>
    })
}

/// A plain-text index of the docs for language models, generated from the catalog.
#[route(GET "./llms.txt")]
async fn llms_txt(cx: &Cx) -> Result<String> {
    let index = catalog::llms_txt();
    Ok(if hosting::mounted() {
        index.replace("](/", "](/prompt/")
    } else {
        index
    })
}

#[cfg(test)]
mod rendering_properties {
    use super::components::code_block::highlight;

    proptest::proptest! {
        #[test]
        fn escape_angle_brackets(source in "[^<>]{0,100}") {
            let code = format!("<{source}>");
            for language in ["rust", "html", "diff", "typescript"] {
                let html = highlight(language, &code).unwrap();
                proptest::prop_assert!(html.contains("&lt;") && html.contains("&gt;"));
            }
        }
    }
}
