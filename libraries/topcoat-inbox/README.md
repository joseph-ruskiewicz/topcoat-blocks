# Topcoat Inbox

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Search messages, filter unread conversations and archive threads.

[Live demo and documentation](https://topcoat-blocks.dev/inbox)

[![Topcoat Inbox demo](../../docs/screenshots/inbox.jpg)](https://topcoat-blocks.dev/inbox)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add message_inbox
```

Import `crate::components::message_inbox::message_inbox`. Serve `crate::components::topcoat_inbox::CSS` as a stylesheet and `crate::components::topcoat_inbox::JS` as a deferred script. See the [demo routes](site/src/inbox.rs).

```rust
use crate::components::topcoat_inbox::Inbox;
let data = Inbox{messages:vec![("Design review".into(),"Can we move the review to Thursday?".into(),true),("Weekly report".into(),"Traffic is up 8% this week.".into(),false),("Artwork".into(),"Your prints are ready.".into(),true)]};
// Inside view!
message_inbox(data: data)
```

Provide a subject, message body and unread flag. All state is local until your application handles inboxchange. Render only messages the current user may read.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39650 cargo run --locked
```

Open http://127.0.0.1:39650/inbox. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p inbox-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/inbox.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
