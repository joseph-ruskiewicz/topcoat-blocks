# Topcoat Reactions

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Toggle named reactions and update counts for one viewer.

[Live demo and documentation](https://topcoat-blocks.dev/reactions)

[![Topcoat Reactions demo](../../docs/screenshots/reactions.jpg)](https://topcoat-blocks.dev/reactions)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add reaction_bar
```

Import `crate::components::reaction_bar::reaction_bar`. Serve `crate::components::topcoat_reactions::CSS` as a stylesheet and `crate::components::topcoat_reactions::JS` as a deferred script. See the [demo routes](site/src/reactions.rs).

```rust
use crate::components::topcoat_reactions::Reactions;
let data = Reactions{counts:vec![("Like".into(),8,false),("Celebrate".into(),3,true),("Helpful".into(),0,false)]};
// Inside view!
reaction_bar(data: data)
```

Pass counts that include the current viewer. Persist reactionchange events by index with an authenticated user ID in your app.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39652 cargo run --locked
```

Open http://127.0.0.1:39652/reactions. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p reactions-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/reactions.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
