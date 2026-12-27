# Topcoat Popover

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Reveal contextual actions in a dismissible nonmodal popup.

[Live demo and documentation](https://topcoat-blocks.dev/popover)

[![Topcoat Popover demo](../../docs/screenshots/popover.jpg)](https://topcoat-blocks.dev/popover)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add action_popover
```

Import `crate::components::action_popover::action_popover`. Serve `crate::components::topcoat_popover::CSS` as a stylesheet and `crate::components::topcoat_popover::JS` as a deferred script. See the [demo routes](site/src/popover.rs).

```rust
use crate::components::topcoat_popover::Popover;
let data = Popover::new("Show details","Team plan","12 of 15 seats are assigned.","View seats").unwrap();
// Inside view!
action_popover(data: data)
```

Build a Popover with a trigger, heading, body and action. Handle popoverchange events with the result. Use a browser with the Popover API.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39655 cargo run --locked
```

Open http://127.0.0.1:39655/popover. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p popover-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/popover.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
