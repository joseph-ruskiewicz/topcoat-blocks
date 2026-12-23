#[allow(dead_code)]
mod components;
mod foundations;
use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{
        RouterBuilderDiscoverExt, error::redirect_permanent, module_router, request::uri, route,
    },
    runtime::RuntimeLayer,
};

#[route(GET "/")]
async fn index(cx: &topcoat::context::Cx) -> topcoat::Result<topcoat::router::response::Response> {
    let dest = uri(cx).query().map_or_else(
        || "/foundations".to_owned(),
        |q| format!("/foundations?{q}"),
    );
    Err(redirect_permanent(dest).into())
}

#[tokio::main]
async fn main() {
    let app = module_router!()
        .assets(AssetBundle::load().unwrap())
        .discover()
        .layer(RuntimeLayer::new())
        .build();
    topcoat::start(app).await.unwrap();
}
