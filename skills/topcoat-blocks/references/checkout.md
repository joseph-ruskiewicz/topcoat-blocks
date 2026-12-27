---
description: Review delivery options and preview an order total without processing payments in Rust applications using topcoat-checkout and Topcoat.
---

# topcoat-checkout

Provide the subtotal in US cents and delivery choices. No financial or personal information is collected. Send the selection to your application for server validation before starting a real checkout.

## Add the component

```sh
topcoat-blocks add checkout_review
```

Serve `crate::components::topcoat_checkout::CSS` as a stylesheet and `crate::components::topcoat_checkout::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::checkout_review::checkout_review;
use crate::components::topcoat_checkout::Order;
let data = Order{subtotal:3100,shipping:vec![("Pickup".into(),0),("Standard".into(),500),("Express".into(),1200)]};
view! {
    checkout_review(data: data)
}
```

## Check the integration

Check delivery totals, review, edit and confirmation. No purchase should occur.

[Documentation and demo](https://topcoat-blocks.dev/checkout) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-checkout)
