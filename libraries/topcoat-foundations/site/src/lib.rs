#![allow(dead_code, unused_imports)]
mod components;
mod foundations;

use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, RouterBuilderDiscoverExt, module_router},
};

pub fn local_router(assets: AssetBundle) -> Router {
    module_router!()
        .assets(assets)
        .discover()
        .layer(topcoat::runtime::RuntimeLayer::new())
        .build()
}
