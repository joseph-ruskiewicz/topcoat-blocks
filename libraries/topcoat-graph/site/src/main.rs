// The topcoat-graph docs site, built with Topcoat and the topcoat-graph components.

// The site includes all chart components and the Topcoat UI controls they use.
#[allow(dead_code)]
mod components;

mod api;
mod catalog;
mod code;
mod examples;
mod graph;
mod guides;
mod playground;
mod shell;

#[cfg(test)]
mod render_tests;

use topcoat::{
    Result,
    asset::{AssetBundle, AssetConfig, RouterBuilderAssetExt},
    context::Cx,
    cookie::CookieLayer,
    font::fontsource::fontsource_font,
    router::{
        LayerFn, Router, RouterBuilderDiscoverExt, Slot, error::redirect_permanent, layout,
        module_router, request::uri,
    },
    runtime::{RuntimeLayer, signal},
    tailwind,
    view::{View, view},
};

const PUBLIC_ORIGIN: &str = "https://topcoat-blocks.dev";
const SOCIAL_IMAGE: &str = "https://topcoat-blocks.dev/graph-social-preview.png";

/// Where the GitHub links point.
pub const GITHUB_URL: &str = "https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-graph";

#[tokio::main]
async fn main() {
    let assets = AssetBundle::load().unwrap();
    if std::env::var_os("VERCEL_IPC_PATH").is_some()
        || std::env::var_os("VERCEL_DEV_PORT").is_some()
    {
        // Vercel serves hashed files from the static output. Topcoat still generates
        // the font CSS and handles playground requests and theme procedures.
        let app = router(AssetConfig::hosted_at("/_topcoat/assets", assets));
        vercel_runtime::run(vercel_runtime::service_fn(
            move |req: vercel_runtime::Request| {
                let app = app.clone();
                async move {
                    let response = app.handle(req.map(topcoat::router::Body::new)).await;
                    let (parts, body) = response.into_parts();
                    let bytes = topcoat::router::to_bytes(body, 8 * 1024 * 1024).await?;
                    Ok::<_, vercel_runtime::Error>(vercel_runtime::Response::from_parts(
                        parts, bytes,
                    ))
                }
            },
        ))
        .await
        .unwrap();
    } else {
        topcoat::start(router(assets)).await.unwrap();
    }
}

/// The application's routes and services.
fn router(assets: impl Into<AssetConfig>) -> Router {
    module_router!()
        .assets(assets)
        .discover()
        // The public proxy preserves /graph. Old links arrive without that prefix.
        .layer(LayerFn::new(None::<&str>, |cx, body, next| {
            Box::pin(async move {
                let request = uri(cx);
                let path = request.path();
                if matches!(path, "/" | "/blocks" | "/llms.txt" | "/docs")
                    || path.starts_with("/docs/")
                    || path.starts_with("/blocks/")
                {
                    let suffix = path.strip_suffix('/').unwrap_or(path);
                    let suffix = if suffix == "/docs" {
                        "/docs/introduction"
                    } else {
                        suffix
                    };
                    let mut target = format!("{PUBLIC_ORIGIN}/graph{suffix}");
                    if let Some(query) = request.query() {
                        target.push('?');
                        target.push_str(query);
                    }
                    return Err(redirect_permanent(target).into());
                }
                next.run(cx, body).await
            })
        }))
        .layer(RuntimeLayer::new())
        .layer(CookieLayer::new())
        .build()
}

/// The document every page sits in, inside the docs shell with the sidebar.
#[layout]
async fn layout(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    // Runtime links keep signals the pages share, so the theme survives navigation. A
    // full load starts from the theme cookie, light when there is none.
    let saved = shell::dark_from_cookie(cx);
    let dark = signal(cx, || saved);
    let path = uri(cx).path().to_owned();
    // Each page is named in its tab; the home page is the site's name alone.
    let title = match catalog::pages().into_iter().find(|page| page.href == path) {
        Some(page) if page.href != "/graph" => format!("{} · topcoat-graph", page.title),
        _ => String::from("topcoat-graph"),
    };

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
                <meta
                    name="description"
                    content="Bar, line, area and pie charts for Topcoat apps, drawn on the server."
                >
                <link rel="canonical" href=(format!("{PUBLIC_ORIGIN}{path}"))>
                <meta property="og:url" content=(format!("{PUBLIC_ORIGIN}{path}"))>
                <meta property="og:type" content="website">
                <meta property="og:title" content=(&title)>
                <meta
                    property="og:description"
                    content="Server-rendered SVG charts for Rust and Topcoat. Try the interactive playground and copy the examples."
                >
                <meta property="og:image" content=(SOCIAL_IMAGE)>
                <meta property="og:image:width" content="1280">
                <meta property="og:image:height" content="640">
                <meta
                    property="og:image:alt"
                    content="Topcoat Graph dashboard with area, donut, line and bar charts"
                >
                <meta name="twitter:card" content="summary_large_image">
                topcoat::dev::script()
                topcoat::runtime::script()
                <script>(topcoat::view::Unescaped::new_unchecked(crate::components::topcoat_graph::JS))</script>
                topcoat::font::link(font: fontsource_font!(GEIST, host: Asset))
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                // Tabs switch with the runtime. Without script, show every panel.
                <noscript>
                    <style>"[role=tabpanel][hidden]{display:block!important}"</style>
                </noscript>
            </head>
            // The body's colors and font come from the theme's base layer.
            <body class="antialiased">
                shell::shell(path: &path, dark: dark, (slot))
            </body>
        </html>
    })
}
