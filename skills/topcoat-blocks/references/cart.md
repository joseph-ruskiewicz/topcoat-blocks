---
description: Adjust quantities, remove items and calculate a subtotal in Rust applications using topcoat-cart and Topcoat.
---

# topcoat-cart

Use US cents and quantities from zero through 99. Treat cartchange as a UI signal only. Recheck availability and totals on your server.

## Add the component

```sh
topcoat-blocks add shopping_cart
```

Serve `crate::components::topcoat_cart::CSS` as a stylesheet and `crate::components::topcoat_cart::JS` as a deferred script. Load both once per page.

## Page example

```rust
use crate::components::shopping_cart::shopping_cart;
use crate::components::topcoat_cart::Cart;
let data = Cart{items:vec![("Canvas tote".into(),1800,1),("Pencil set".into(),650,2)]};
view! {
    shopping_cart(data: data)
}
```

## Check the integration

Test zero quantities and removing the final product.

[Documentation and demo](https://topcoat-blocks.dev/cart) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-cart)
