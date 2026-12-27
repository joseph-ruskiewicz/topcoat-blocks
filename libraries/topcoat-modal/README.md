# Topcoat Modal

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Confirm or cancel an action in a native modal dialog.

[Live demo and documentation](https://topcoat-blocks.dev/modal)

[![Topcoat Modal demo](../../docs/screenshots/modal.jpg)](https://topcoat-blocks.dev/modal)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add confirm_modal
```

Import `crate::components::confirm_modal::confirm_modal`. Serve `crate::components::topcoat_modal::CSS` as a stylesheet and `crate::components::topcoat_modal::JS` as a deferred script. See the [demo routes](site/src/modal.rs).

```rust
use crate::components::topcoat_modal::Modal;
let data = Modal::new("Review changes","Publish this draft?","The demo only records your selection.","Publish").unwrap();
// Inside view!
confirm_modal(data: data)
```

Build a Modal with a trigger, heading, body and action. Handle modalchange events with the result. Keep the native dialog focus behavior.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39653 cargo run --locked
```

Open http://127.0.0.1:39653/modal. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p modal-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/modal.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
