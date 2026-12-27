# Topcoat Breadcrumbs

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Collapse long breadcrumb trails and navigate to ancestors.

[Live demo and documentation](https://topcoat-blocks.dev/breadcrumbs)

[![Topcoat Breadcrumbs demo](../../docs/screenshots/breadcrumbs.jpg)](https://topcoat-blocks.dev/breadcrumbs)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add breadcrumb_trail
```

Import `crate::components::breadcrumb_trail::breadcrumb_trail`. Serve `crate::components::topcoat_breadcrumbs::CSS` as a stylesheet and `crate::components::topcoat_breadcrumbs::JS` as a deferred script. See the [demo routes](site/src/breadcrumbs.rs).

```rust
use crate::components::topcoat_breadcrumbs::Trail;
let data = Trail::new(&["Home","Studio","Design","Brand","Logos"]).unwrap();
// Inside view!
breadcrumb_trail(data: data)
```

Use Trail::new for ordered labels. The current position emits trailchange. Map the index to application routes inside your own handler.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39643 cargo run --locked
```

Open http://127.0.0.1:39643/breadcrumbs. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p breadcrumbs-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/breadcrumbs.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
