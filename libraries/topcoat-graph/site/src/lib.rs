#![allow(dead_code)]
// Share the standalone application's layout, routes and middleware.
include!("main.rs");
pub fn local_router(assets: AssetBundle) -> Router {
    router(assets)
}
