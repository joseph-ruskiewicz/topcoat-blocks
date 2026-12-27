# Topcoat Drawer

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Open a side panel for contextual details and actions.

[Live demo and documentation](https://topcoat-blocks.dev/drawer)

[![Topcoat Drawer demo](../../docs/screenshots/drawer.jpg)](https://topcoat-blocks.dev/drawer)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add side_drawer
```

Import `crate::components::side_drawer::side_drawer`. Serve `crate::components::topcoat_drawer::CSS` as a stylesheet and `crate::components::topcoat_drawer::JS` as a deferred script. See the [demo routes](site/src/drawer.rs).

```rust
use crate::components::topcoat_drawer::Drawer;
let data = Drawer::new("View shipment","Shipment 1842","In transit. Your parcel is due on Friday.","Acknowledge").unwrap();
// Inside view!
side_drawer(data: data)
```

Build a Drawer with a trigger, heading, body and action. Handle drawerchange events with the result. Keep the native dialog focus behavior.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39654 cargo run --locked
```

Open http://127.0.0.1:39654/drawer. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p drawer-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/drawer.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
