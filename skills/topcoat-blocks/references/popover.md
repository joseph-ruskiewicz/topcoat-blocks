---
description: Reveal contextual actions in a dismissible nonmodal popup in Rust applications using topcoat-popover and Topcoat.
---

# topcoat-popover

Build a Popover with a trigger, heading, body and action. Handle popoverchange events with the result. Use a browser with the Popover API.

## Add the component

```sh
topcoat-blocks add action_popover
```

Serve `crate::components::topcoat_popover::CSS` as a stylesheet and `crate::components::topcoat_popover::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::action_popover::action_popover;
use crate::components::topcoat_popover::Popover;
let data = Popover::new("Show details","Team plan","12 of 15 seats are assigned.","View seats").unwrap();
view! {
    action_popover(data: data)
}
```

## Check the integration

Check Escape, keyboard activation and focus restoration after closing.

[Documentation and demo](https://topcoat-blocks.dev/popover) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-popover)
