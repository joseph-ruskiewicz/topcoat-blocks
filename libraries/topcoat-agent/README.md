# Topcoat Agent

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Track task progress with pause, resume and cancellation controls.

[Live demo and documentation](https://topcoat-blocks.dev/agent)

[![Topcoat Agent demo](../../docs/screenshots/agent.jpg)](https://topcoat-blocks.dev/agent)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add the component in your Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add agent_run
```

Import `crate::components::agent_run::agent_run`. Serve `crate::components::topcoat_agent::CSS` as a stylesheet and `crate::components::topcoat_agent::JS` as a deferred script. See the [demo routes](site/src/agent.rs).

```rust
use crate::components::topcoat_agent::AgentRun;
let data = AgentRun::new(&["Read project notes","Group action items","Draft a weekly update"]);
// Inside view!
agent_run(data: data)
```

Pass ordered task labels to AgentRun::new. Handle agentrequest to start, pause or cancel a run. Dispatch agentstate with state and count on the block. Only the preview advances on a timer.


## Run the demo

Use Rust stable and the Topcoat 0.12 CLI.

```sh
cd site
topcoat asset bundle
HOST=127.0.0.1 PORT=39644 cargo run --locked
```

Open http://127.0.0.1:39644/agent. Add ?embed=1 to hide navigation and docs.

## Development

Edit the Rust components in [components/](components/), shared logic in [helpers/](helpers/), and browser assets in [assets/](assets/). The demo compiles these files directly.

Run `cargo test --locked -p agent-demo` from this library’s directory. With the demo running, use `node tests/demo.cjs` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for a custom module directory or browser executable.

MIT licensed.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/agent.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
