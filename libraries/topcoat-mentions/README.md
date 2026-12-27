# Topcoat Mentions

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Complete handles inside a message with keyboard suggestions.

[Live demo and documentation](https://topcoat-blocks.dev/mentions)

[![Topcoat Mentions demo](../../docs/screenshots/mentions.jpg)](https://topcoat-blocks.dev/mentions)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add mention_input
```

Import `crate::components::mention_input::mention_input`. Serve `crate::components::topcoat_mentions::CSS` as a stylesheet and `crate::components::topcoat_mentions::JS` as a deferred script. See the [demo routes](site/src/mentions.rs).

```rust
use crate::components::topcoat_mentions::Directory;
let data = Directory::new(&["alex","alina","casey","morgan","sam"]);
// Inside view!
mention_input(data: data)
```

Supply unique handles without the leading at sign. Listen for the mention event. Resolve permissions and notification recipients in your application.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39651 cargo run --locked
```

Open http://127.0.0.1:39651/mentions. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p mentions-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/mentions.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
