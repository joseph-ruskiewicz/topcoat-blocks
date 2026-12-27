# Topcoat Cart

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Adjust quantities, remove items and calculate a subtotal.

[Live demo and documentation](https://topcoat-blocks.dev/cart)

[![Topcoat Cart demo](../../docs/screenshots/cart.jpg)](https://topcoat-blocks.dev/cart)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add shopping_cart
```

Import `crate::components::shopping_cart::shopping_cart`. Serve `crate::components::topcoat_cart::CSS` as a stylesheet and `crate::components::topcoat_cart::JS` as a deferred script. See the [demo routes](site/src/cart.rs).

```rust
use crate::components::topcoat_cart::Cart;
let data = Cart{items:vec![("Canvas tote".into(),1800,1),("Pencil set".into(),650,2)]};
// Inside view!
shopping_cart(data: data)
```

Use US cents and quantities from zero through 99. Treat cartchange as a UI signal only. Recheck availability and totals on your server.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39648 cargo run --locked
```

Open http://127.0.0.1:39648/cart. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p cart-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/cart.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
