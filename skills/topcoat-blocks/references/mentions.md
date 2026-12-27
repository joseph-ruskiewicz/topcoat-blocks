---
description: Complete handles inside a message with keyboard suggestions in Rust applications using topcoat-mentions and Topcoat.
---

# topcoat-mentions

Supply unique handles without the leading at sign. Listen for the mention event. Resolve permissions and notification recipients in your application.

## Add the component

```sh
topcoat-blocks add mention_input
```

Serve `crate::components::topcoat_mentions::CSS` as a stylesheet and `crate::components::topcoat_mentions::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::mention_input::mention_input;
use crate::components::topcoat_mentions::Directory;
let data = Directory::new(&["alex","alina","casey","morgan","sam"]);
view! {
    mention_input(data: data)
}
```

## Check the integration

Check insertion in the middle of text, Escape and arrow navigation.

[Documentation and demo](https://topcoat-blocks.dev/mentions) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-mentions)
