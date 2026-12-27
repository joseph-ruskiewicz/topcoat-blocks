---
description: Compare monthly and annual plan prices with a billing toggle in Rust applications using topcoat-pricing and Topcoat.
---

# topcoat-pricing

Store prices in integer US cents. Use the planchange event for a selection and validate every price again on your server.

## Add the component

```sh
topcoat-blocks add plan_picker
```

Serve `crate::components::topcoat_pricing::CSS` as a stylesheet and `crate::components::topcoat_pricing::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::plan_picker::plan_picker;
use crate::components::topcoat_pricing::Pricing;
let data = Pricing{plans:vec![("Starter".into(),900,9000),("Team".into(),2400,24000),("Studio".into(),4900,49000)]};
view! {
    plan_picker(data: data)
}
```

## Check the integration

Check annual billing and the selected plan total.

[Documentation and demo](https://topcoat-blocks.dev/pricing) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-pricing)
