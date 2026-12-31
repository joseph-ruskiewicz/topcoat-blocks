use crate::components::schema_display::schema_display;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        schema_display(
            name: "Profile",
            open: true,
            fields: &[("address", "object", true, "Shipping destination")],
            schema_display(
                name: "Address",
                fields: &[
                    ("city", "string", true, "Delivery city"),
                    ("zip", "string", false, "Postal code"),
                ]
            )
        )
    })
}
