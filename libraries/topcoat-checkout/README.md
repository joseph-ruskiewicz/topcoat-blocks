# Topcoat Checkout

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Review delivery options and preview an order total without processing payments.

[Live demo and documentation](https://topcoat-blocks.dev/checkout)

[![Topcoat Checkout demo](../../docs/screenshots/checkout.jpg)](https://topcoat-blocks.dev/checkout)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add checkout_review
```

Import `crate::components::checkout_review::checkout_review`. Serve `crate::components::topcoat_checkout::CSS` as a stylesheet and `crate::components::topcoat_checkout::JS` as a deferred script. See the [demo routes](site/src/checkout.rs).

```rust
use crate::components::topcoat_checkout::Order;
let data = Order{subtotal:3100,shipping:vec![("Pickup".into(),0),("Standard".into(),500),("Express".into(),1200)]};
// Inside view!
checkout_review(data: data)
```

Provide the subtotal in US cents and delivery choices. No financial or personal information is collected. Send the selection to your application for server validation before starting a real checkout.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39649 cargo run --locked
```

Open http://127.0.0.1:39649/checkout. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p checkout-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/checkout.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
