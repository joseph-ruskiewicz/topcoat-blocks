---
description: Open a side panel for contextual details and actions in Rust applications using topcoat-drawer and Topcoat.
---

# topcoat-drawer

Build a Drawer with a trigger, heading, body and action. Handle drawerchange events with the result. Keep the native dialog focus behavior.

## Add the component

```sh
topcoat-blocks add side_drawer
```

Serve `crate::components::topcoat_drawer::CSS` as a stylesheet and `crate::components::topcoat_drawer::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::side_drawer::side_drawer;
use crate::components::topcoat_drawer::Drawer;
let data = Drawer::new("View shipment","Shipment 1842","In transit. Your parcel is due on Friday.","Acknowledge").unwrap();
view! {
    side_drawer(data: data)
}
```

## Check the integration

Check Escape, keyboard activation and focus restoration after closing.

[Documentation and demo](https://topcoat-blocks.dev/drawer) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-drawer)
