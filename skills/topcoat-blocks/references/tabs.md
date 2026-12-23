---
description: Switch accessible panels with arrow keys and Home or End in Rust applications using topcoat-tabs and Topcoat.
---

# topcoat-tabs

Use Tabs::views for Rust views or Tabs::new for plain text. Each panel stays mounted when you switch tabs. Use the arrow keys, Home or End to change tabs. Listen for tabchange to sync the selected index.

## Add the component

```sh
topcoat-blocks add tab_group
# For the progress bar in this example
topcoat ui add progress
```

Serve `crate::components::topcoat_tabs::CSS` as a stylesheet and `crate::components::topcoat_tabs::JS` as a deferred script. Load both once per page.

## Page example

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

## Check the integration

Check wrapping focus, a single visible panel and independent tab groups.

[Documentation and demo](https://topcoat-blocks.dev/tabs) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-tabs)
