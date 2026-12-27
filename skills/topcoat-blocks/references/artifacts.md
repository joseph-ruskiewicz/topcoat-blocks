---
description: Inspect, compare and download versioned text artifacts in Rust applications using topcoat-artifacts and Topcoat.
---

# topcoat-artifacts

Use Artifacts::new with version names and plain text. Render untrusted text as text only. The comparison shows changes against the previous version.

## Add the component

```sh
topcoat-blocks add artifact_viewer
```

Serve `crate::components::topcoat_artifacts::CSS` as a stylesheet and `crate::components::topcoat_artifacts::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::artifact_viewer::artifact_viewer;
use crate::components::topcoat_artifacts::Artifacts;
let data = Artifacts::new(&[("Draft 1","New chart types are available."),("Draft 2","Explore three new chart types.\nStart with the weekly dashboard.")],1).unwrap();
view! {
    artifact_viewer(data: data)
}
```

## Check the integration

Select a different revision, compare its text and verify the downloaded file.

[Documentation and demo](https://topcoat-blocks.dev/artifacts) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-artifacts)
