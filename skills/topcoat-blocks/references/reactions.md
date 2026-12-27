---
description: Toggle named reactions and update counts for one viewer in Rust applications using topcoat-reactions and Topcoat.
---

# topcoat-reactions

Pass counts that include the current viewer. Persist reactionchange events by index with an authenticated user ID in your app.

## Add the component

```sh
topcoat-blocks add reaction_bar
```

Serve `crate::components::topcoat_reactions::CSS` as a stylesheet and `crate::components::topcoat_reactions::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::reaction_bar::reaction_bar;
use crate::components::topcoat_reactions::Reactions;
let data = Reactions{counts:vec![("Like".into(),8,false),("Celebrate".into(),3,true),("Helpful".into(),0,false)]};
view! {
    reaction_bar(data: data)
}
```

## Check the integration

Check removal, toggling twice and independent counters.

[Documentation and demo](https://topcoat-blocks.dev/reactions) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-reactions)
