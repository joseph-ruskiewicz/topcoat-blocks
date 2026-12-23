//! Mount the docs at /prompt on Topcoat Blocks. The standalone server stays at /.
use crate::live::chat::Demo;
use std::sync::Arc;
use topcoat::{
    asset::AssetConfig,
    router::{Body, RemoteAddr},
    session::{Token, TokenHash},
};

use vercel_runtime::{Error, Request, Response};

pub const PUBLIC: &str = "https://topcoat-blocks.dev/prompt";

pub fn mounted() -> bool {
    cfg!(feature = "local-catalog")
        || std::env::var_os("VERCEL_IPC_PATH").is_some()
        || std::env::var_os("VERCEL_DEV_PORT").is_some()
}

pub fn url(path: &str) -> String {
    if mounted() && path.starts_with('/') {
        format!("/prompt{}", if path == "/" { "" } else { path })
    } else {
        path.to_owned()
    }
}

// Topcoat's auto-generated runtime URLs are shared across apps. Explicit
// /prompt/actions paths stay intact, while the page router sees its usual paths.
pub(crate) fn local_path(path: &str) -> Option<&str> {
    match path {
        "/prompt" | "/prompt/" => Some("/"),
        p if cfg!(debug_assertions) && p.starts_with("/_topcoat/") => Some(p),
        p if p.starts_with("/prompt/actions/") => Some(p),
        p if p.starts_with("/prompt/docs/")
            || p.starts_with("/prompt/full/")
            || matches!(
                p,
                "/prompt/chat.js"
                    | "/prompt/blocks"
                    | "/prompt/llms.txt"
                    | "/prompt/social.png"
                    | "/prompt/showcase"
            ) =>
        {
            p.strip_prefix("/prompt")
        }
        _ => None,
    }
}

// The router is owned by the socket while connected. Each connection
// has its own scripted Chat and a server-generated live session token.
pub(crate) struct Connection {
    demo: Demo,
    id: TokenHash,
}
impl Drop for Connection {
    fn drop(&mut self) {
        self.demo.disconnect(&self.id);
    }
}

pub async fn run(demo: Demo, assets: AssetConfig) -> Result<(), Error> {
    let app = crate::router(demo.clone(), assets.clone());
    vercel_runtime::run(vercel_runtime::service_fn(move |mut req: Request| {
        let mut app = app.clone();
        let demo = demo.clone();
        let assets = assets.clone();
        async move {
            let Some(path) = local_path(req.uri().path()).map(str::to_owned) else {
                return Ok::<_, Error>(Response::builder().status(404).body(Vec::new())?);
            };
            let chat = matches!(path.as_str(), "/full/live" | "/full/chat-app");
            if req.headers().contains_key("sec-websocket-protocol") {
                let host = req
                    .headers()
                    .get("host")
                    .and_then(|h| h.to_str().ok())
                    .unwrap_or_default();
                let origin = req.headers().get("origin").and_then(|v| v.to_str().ok());
                let same_origin = origin == Some(format!("https://{host}").as_str())
                    || (cfg!(debug_assertions)
                        && origin == Some(format!("http://{host}").as_str()));
                if !chat || !same_origin {
                    return Ok(Response::builder().status(403).body(Vec::new())?);
                }
                let token = Token::random();
                let connection = Arc::new(Connection {
                    demo: demo.clone(),
                    id: token.hash(),
                });
                req.headers_mut()
                    .insert("cookie", format!("__Host-demo={}", token.encode()).parse()?);
                if let Some(ip) = req
                    .headers()
                    .get("x-real-ip")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<std::net::IpAddr>().ok())
                {
                    req.extensions_mut().insert(RemoteAddr((ip, 0).into()));
                }
                app = crate::build_router(demo, assets, Some(connection));
            }
            let mut parts = req.uri().clone().into_parts();
            let query = req
                .uri()
                .query()
                .map(|q| format!("?{q}"))
                .unwrap_or_default();
            parts.path_and_query = Some(format!("{path}{query}").parse()?);
            *req.uri_mut() = parts.try_into()?;
            let response = app.handle(req.map(Body::new)).await;
            let (mut parts, body) = response.into_parts();
            if chat {
                parts
                    .headers
                    .insert("cache-control", "private, no-store".parse()?);
            }
            let bytes = topcoat::router::to_bytes(body, 8 * 1024 * 1024).await?;
            Ok(Response::from_parts(parts, bytes.to_vec()))
        }
    }))
    .await
}

#[test]
fn mount_is_scoped_to_prompt() {
    assert_eq!(local_path("/prompt"), Some("/"));
    assert_eq!(local_path("/prompt/docs/message"), Some("/docs/message"));
    assert_eq!(
        local_path("/prompt/actions/theme"),
        Some("/prompt/actions/theme")
    );
    assert_eq!(local_path("/graph"), None);
    assert_eq!(local_path("/prompt/_topcoat/runtime"), None);
}
