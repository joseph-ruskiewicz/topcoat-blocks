//! One listener for the catalog, standalone Topcoat routers and exported previews.
use regex::Regex;
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
use topcoat::{
    asset::AssetBundle,
    context::Cx,
    router::{
        Body, Layer, LayerFuture, Next, Router,
        request::{self, Request},
        response::Response,
    },
};
use topcoat_asset::{Bundler, BundlerConfig};

pub async fn serve() {
    let assets = tokio::task::spawn_blocking(prepare).await.unwrap();
    let mut apps = HashMap::new();
    macro_rules! mount {
        ($($name:literal => $app:ident),*) => {
            $(apps.insert($name, $app::local_router(assets.clone()));)*
        }
    }
    mount!(
        "graph" => graph_demo, "grid" => grid_demo, "calendar" => calendar_demo,
        "tree" => tree_demo, "upload" => upload_demo, "forms" => forms_demo,
        "flow" => flow_demo, "kanban" => kanban_demo, "command" => command_demo,
        "editor" => editor_demo, "dashboard" => dashboard_demo,
        "foundations" => foundations_demo
    );
    apps.insert("prompt", prompt_demo::local_router(assets.clone()).await);
    let root = super::site(assets);
    let site = Catalog {
        books: crate::pages::books(&root).await,
        root,
        apps,
        pages: pages(),
        catalog: crate::pages::routes(),
    };
    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = env::var("PORT").unwrap_or_else(|_| "4000".into());
    let listener = tokio::net::TcpListener::bind(format!("{host}:{port}"))
        .await
        .unwrap();
    eprintln!(
        "Topcoat Blocks at http://{}/",
        listener.local_addr().unwrap()
    );
    topcoat::serve(listener, Router::builder().layer(site).build())
        .await
        .unwrap();
}

fn prepare() -> AssetBundle {
    let binary = env::current_exe().unwrap();
    let dir = binary.parent().unwrap().join("local-assets");
    Bundler::new(&BundlerConfig::new().cache_dir(binary.parent().unwrap().join("local-cache")))
        .bundle(&fs::read(binary).unwrap(), &dir)
        .expect("bundle local assets");
    let navigation: serde_json::Value = serde_json::from_str(crate::pages::NAV).unwrap();
    let blocks = navigation["blockExamples"].as_object().unwrap();
    if [
        "docs-index.json",
        "patterns/login_form.html",
        "modules/foundations/sheet.html",
        "workspace.html",
        "code/sales-dashboard.html",
        "sales-dashboard.zip",
    ]
    .iter()
    .any(|file| !Path::new("dist").join(file).is_file())
        || !fs::read_to_string("dist/docs-index.json")
            .ok()
            .and_then(|data| serde_json::from_str::<serde_json::Value>(&data).ok())
            .is_some_and(|index| blocks.keys().all(|name| index[name]["block"] == true))
        || fs::read_to_string("dist/registry.js").ok().as_deref()
            != Some(include_str!("../static/registry.js"))
    {
        assert!(
            Command::new("sh")
                .arg("scripts/prepare-local.sh")
                .status()
                .unwrap()
                .success(),
            "could not build the static previews"
        );
    }
    AssetBundle::load_dir(dir).unwrap()
}

struct Catalog {
    root: Router,
    catalog: crate::pages::Routes,
    books: crate::pages::Books,
    apps: HashMap<&'static str, Router>,
    pages: Vec<(Regex, bool, Page)>,
}

enum Page {
    File(String),
    Redirect(String),
    EmbeddedApp,
}

fn pages() -> Vec<(Regex, bool, Page)> {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../vercel/config.json")).unwrap();
    config["routes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|rule| {
            let pattern = rule["src"].as_str()?;
            let needs_embed = rule.get("has").is_some();
            let page = if let Some(location) = rule["headers"]["Location"].as_str() {
                Page::Redirect(location.to_owned())
            } else {
                let dest = rule["dest"].as_str()?;
                if dest.ends_with(".html") {
                    Page::File(dest.trim_start_matches('/').to_owned())
                } else if needs_embed {
                    Page::EmbeddedApp
                } else {
                    return None;
                }
            };
            Some((Regex::new(pattern).unwrap(), needs_embed, page))
        })
        .collect()
}

impl Layer for Catalog {
    fn path(&self) -> Option<&topcoat::router::Path> {
        None
    }

    fn handle<'a>(&'a self, cx: &'a Cx, body: Body, _: Next<'a>) -> LayerFuture<'a> {
        Box::pin(async move {
            let mut req = Request::from_parts(request::parts(cx).clone(), body);
            let path = req.uri().path().to_owned();
            let embed = req
                .uri()
                .query()
                .is_some_and(|q| q.split('&').any(|v| v == "embed=1"));
            let get = matches!(req.method().as_str(), "GET" | "HEAD");
            if get {
                if let Some(key) =
                    crate::pages::book_key(&path, req.uri().query().unwrap_or_default())
                {
                    let default = crate::pages::book_key(&path, "").unwrap();
                    let html = self.books.get(&key).unwrap_or(&self.books[&default]);
                    return Ok(Response::builder()
                        .header("Content-Type", "text/html; charset=utf-8")
                        .body(Body::from(html.clone()))
                        .unwrap());
                }
                let key = crate::pages::canonical(&path);
                if let Some(suffix) = key.strip_prefix("/components/") {
                    let target = format!("/blocks/{suffix}");
                    if self.catalog.contains_key(&target) {
                        return Ok(Response::builder()
                            .status(307)
                            .header("Location", target)
                            .body(Body::from(""))
                            .unwrap());
                    }
                }
                if let Some(page) = self.catalog.get(&key) {
                    req.extensions_mut().insert(page.clone());
                    *req.uri_mut() = "/".parse().unwrap();
                    return Ok(self.root.handle(req).await);
                }
            }
            let page = match self
                .pages
                .iter()
                .find(|(re, needs_embed, _)| (!needs_embed || embed) && re.is_match(&path))
            {
                Some((_, _, Page::Redirect(location))) => {
                    return Ok(Response::builder()
                        .status(307)
                        .header("Location", location.as_str())
                        .body(Body::from(""))
                        .unwrap());
                }
                Some((_, _, Page::File(file))) => Some(file.as_str()),
                _ => None,
            };
            let name = path.split('/').nth(1).unwrap_or_default();
            if let Some(app) = self.apps.get(name) {
                if name == "prompt" {
                    if let Some(local) = prompt_demo::local_path(&path) {
                        let query = req
                            .uri()
                            .query()
                            .map(|q| format!("?{q}"))
                            .unwrap_or_default();
                        *req.uri_mut() = format!("{local}{query}").parse().unwrap();
                    }
                }
                return Ok(app.handle(req).await);
            }
            if get {
                let route = match page {
                    Some("index.html") => Some("/"),
                    Some("docs.html") => Some("/docs"),
                    Some("topcoat-blocks.html") => Some("/topcoat-blocks"),
                    _ => None,
                };
                if let Some(route) = route {
                    let query = req
                        .uri()
                        .query()
                        .map(|q| format!("?{q}"))
                        .unwrap_or_default();
                    *req.uri_mut() = format!("{route}{query}").parse().unwrap();
                }
            }
            let range = req.headers().get("range").cloned();
            let response = self.root.handle(req).await;
            if !get || response.status() != 404 {
                return Ok(response);
            }
            let file = page.unwrap_or_else(|| path.trim_start_matches('/'));
            for dir in ["static", "dist"] {
                if let Some(res) =
                    read_file(dir, file, range.as_ref().and_then(|v| v.to_str().ok())).await
                {
                    return Ok(res);
                }
            }
            Ok(response)
        })
    }
}

async fn read_file(dir: &str, file: &str, range: Option<&str>) -> Option<Response> {
    let root = PathBuf::from(dir).canonicalize().ok()?;
    let path = root.join(file).canonicalize().ok()?;
    if !path.starts_with(root) || !path.is_file() {
        return None;
    }
    let mime = mime_guess::from_path(&path).first_or_octet_stream();
    let bytes = tokio::fs::read(path).await.ok()?;
    let mut response = Response::builder().header("Content-Type", mime.as_ref());
    if matches!(mime.type_().as_str(), "audio" | "video") {
        response = response.header("Accept-Ranges", "bytes");
        let len = bytes.len();
        if let Some((start, end)) = range.and_then(|v| media_range(v, len)) {
            if start >= end {
                return response
                    .status(416)
                    .header("Content-Range", format!("bytes */{len}"))
                    .body(Body::from(Vec::<u8>::new()))
                    .ok();
            }
            return response
                .status(206)
                .header("Content-Range", format!("bytes {start}-{}/{len}", end - 1))
                .body(Body::from(bytes[start..end].to_vec()))
                .ok();
        }
    }
    response.body(Body::from(bytes)).ok()
}

// Browser media controls use single byte ranges to seek. Ignore multipart requests.
fn media_range(header: &str, len: usize) -> Option<(usize, usize)> {
    let (first, last) = header.strip_prefix("bytes=")?.split_once('-')?;
    if first.is_empty() {
        return Some((len.saturating_sub(last.parse().ok()?), len));
    }
    let start = first.parse().ok()?;
    let end = if last.is_empty() {
        len
    } else {
        last.parse::<usize>().ok()?.saturating_add(1).min(len)
    };
    Some((start, end))
}
