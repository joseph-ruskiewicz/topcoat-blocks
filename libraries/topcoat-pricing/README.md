# Topcoat Pricing

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Compare monthly and annual plan prices with a billing toggle.

[Live demo and documentation](https://topcoat-blocks.dev/pricing)

[![Topcoat Pricing demo](../../docs/screenshots/pricing.jpg)](https://topcoat-blocks.dev/pricing)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add plan_picker
```

Import `crate::components::plan_picker::plan_picker`. Serve `crate::components::topcoat_pricing::CSS` as a stylesheet and `crate::components::topcoat_pricing::JS` as a deferred script. See the [demo routes](site/src/pricing.rs).

```rust
use crate::components::topcoat_pricing::Pricing;
let data = Pricing{plans:vec![("Starter".into(),900,9000),("Team".into(),2400,24000),("Studio".into(),4900,49000)]};
// Inside view!
plan_picker(data: data)
```

Store prices in integer US cents. Use the planchange event for a selection and validate every price again on your server.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39647 cargo run --locked
```

Open http://127.0.0.1:39647/pricing. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p pricing-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/pricing.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
