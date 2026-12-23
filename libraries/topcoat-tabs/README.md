# Topcoat Tabs

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Switch accessible panels with arrow keys and Home or End.

[Live demo and documentation](https://topcoat-blocks.dev/tabs)

[![Topcoat Tabs demo](../../docs/screenshots/tabs.jpg)](https://topcoat-blocks.dev/tabs)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add tab_group
# For the progress bar in this example
topcoat ui add progress
```

Import `crate::components::tab_group::tab_group`. Serve `crate::components::topcoat_tabs::CSS` as a stylesheet and `crate::components::topcoat_tabs::JS` as a deferred script. See the [demo routes](site/src/tabs.rs).

```rust
use crate::components::{progress::progress, tab_group::tab_group, topcoat_tabs::Tabs};
use topcoat::view::{Child, attributes, view};

let data = Tabs::views(vec![
    ("Summary", Child::new(view! {
        <h2>"Launch the fall collection"</h2>
        <p>"2 of 3 samples approved"</p>
        progress(value: 2.0, max: 3.0, attrs: attributes! { aria-label="Sample approvals" })
    })),
    ("Tasks", Child::new(view! {
        <fieldset>
            <legend>"Launch checklist"</legend>
            <label><input type="checkbox" checked=(true)> "Approve samples"</label>
            <label><input type="checkbox" checked=(true)> "Write product descriptions"</label>
            <label><input type="checkbox"> "Finish product photography"</label>
        </fieldset>
    })),
    ("Notes", Child::new(view! {
        <article>
            <h2>"Tuesday review"</h2>
            <p>"Bring the linen samples and compare them with the studio shots."</p>
        </article>
    })),
], 0).unwrap();

view! { tab_group(data: data) }
```

Use Tabs::views for Rust views or Tabs::new for plain text. Each panel stays mounted when you switch tabs. Use the arrow keys, Home or End to change tabs. Listen for tabchange to sync the selected index.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39642 cargo run --locked
```

Open http://127.0.0.1:39642/tabs. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p tabs-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/tabs.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
