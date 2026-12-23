#![allow(dead_code)]
// Share the standalone application's layout, routes and middleware.
include!("main.rs");

pub async fn local_router(assets: AssetBundle) -> Router {
    router(Demo::new(endpoints().await), assets)
}

pub fn local_path(path: &str) -> Option<&str> {
    hosting::local_path(path)
}
