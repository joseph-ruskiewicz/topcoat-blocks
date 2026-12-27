---
description: Collapse long breadcrumb trails and navigate to ancestors in Rust applications using topcoat-breadcrumbs and Topcoat.
---

# topcoat-breadcrumbs

Use Trail::new for ordered labels. The current position emits trailchange. Map the index to application routes inside your own handler.

## Add the component

```sh
topcoat-blocks add breadcrumb_trail
```

Serve `crate::components::topcoat_breadcrumbs::CSS` as a stylesheet and `crate::components::topcoat_breadcrumbs::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::breadcrumb_trail::breadcrumb_trail;
use crate::components::topcoat_breadcrumbs::Trail;
let data = Trail::new(&["Home","Studio","Design","Brand","Logos"]).unwrap();
view! {
    breadcrumb_trail(data: data)
}
```

## Check the integration

Check expansion and moving back to an earlier level.

[Documentation and demo](https://topcoat-blocks.dev/breadcrumbs) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-breadcrumbs)
