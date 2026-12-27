# Topcoat Artifacts

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Inspect, compare and download versioned text artifacts.

[Live demo and documentation](https://topcoat-blocks.dev/artifacts)

[![Topcoat Artifacts demo](../../docs/screenshots/artifacts.jpg)](https://topcoat-blocks.dev/artifacts)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add artifact_viewer
```

Import `crate::components::artifact_viewer::artifact_viewer`. Serve `crate::components::topcoat_artifacts::CSS` as a stylesheet and `crate::components::topcoat_artifacts::JS` as a deferred script. See the [demo routes](site/src/artifacts.rs).

```rust
use crate::components::topcoat_artifacts::Artifacts;
let data = Artifacts::new(&[("Draft 1","New chart types are available."),("Draft 2","Explore three new chart types.\nStart with the weekly dashboard.")],1).unwrap();
// Inside view!
artifact_viewer(data: data)
```

Use Artifacts::new with version names and plain text. Render untrusted text as text only. The comparison shows changes against the previous version.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39645 cargo run --locked
```

Open http://127.0.0.1:39645/artifacts. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p artifacts-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/artifacts.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
