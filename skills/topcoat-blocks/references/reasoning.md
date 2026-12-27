---
description: Show a reviewable decision summary with evidence and assumptions in Rust applications using topcoat-reasoning and Topcoat.
---

# topcoat-reasoning

Supply authored explanations and evidence references intended for readers. Use public summaries only. Do not collect private model reasoning or hidden prompts.

## Add the component

```sh
topcoat-blocks add decision_log
```

Serve `crate::components::topcoat_reasoning::CSS` as a stylesheet and `crate::components::topcoat_reasoning::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::decision_log::decision_log;
use crate::components::topcoat_reasoning::DecisionLog;
let data = DecisionLog::new(&[("Decision","Add a second morning class."),("Evidence","Booking report shows 96% occupancy."),("Assumption","The instructor is available on Fridays.")]);
view! {
    decision_log(data: data)
}
```

## Check the integration

Filter entries by evidence and restore the entire record.

[Documentation and demo](https://topcoat-blocks.dev/reasoning) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-reasoning)
