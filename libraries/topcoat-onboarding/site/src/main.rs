mod onboarding_variant_1;
mod onboarding_variant_2;
mod components;
mod onboarding;

use topcoat::{
    asset::{AssetBundle, AssetConfig, RouterBuilderAssetExt},
    context::Cx,
    router::{
        Router, RouterBuilderDiscoverExt, error::redirect_permanent, module_router, request::uri,
        route,
    },
};

#[route(GET "/")]
async fn index(cx: &Cx) -> topcoat::Result<topcoat::router::response::Response> {
    let dest = uri(cx)
        .query()
        .map_or_else(|| "/onboarding".to_owned(), |q| format!("/onboarding?{q}"));
    Err(redirect_permanent(dest).into())
}

#[tokio::main]
async fn main() {
    let assets = AssetBundle::load().unwrap();
    if std::env::var_os("VERCEL_IPC_PATH").is_some()
        || std::env::var_os("VERCEL_DEV_PORT").is_some()
    {
        // Vercel serves the hashed stylesheet from the shared static output.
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
    module_router!().assets(assets).discover().build()
}
