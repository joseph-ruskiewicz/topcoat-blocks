---
description: Track task progress with pause, resume and cancellation controls in Rust applications using topcoat-agent and Topcoat.
---

# topcoat-agent

Pass ordered task labels to AgentRun::new. Handle agentchange notifications in your application. This component simulates progress and never runs tools or contacts a model.

## Add the component

```sh
topcoat-blocks add agent_run
```

Serve `crate::components::topcoat_agent::CSS` as a stylesheet and `crate::components::topcoat_agent::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::agent_run::agent_run;
use crate::components::topcoat_agent::AgentRun;
let data = AgentRun::new(&["Read project notes","Group action items","Draft a weekly update"]);
view! {
    agent_run(data: data)
}
```

## Check the integration

Pause a run, verify that progress stops and cancel without completing the remaining steps.

[Documentation and demo](https://topcoat-blocks.dev/agent) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-agent)
