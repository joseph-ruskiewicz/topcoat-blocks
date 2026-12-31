use crate::components::schema_display::schema_display;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        schema_display(
            attrs: attributes! { class="max-w-xl" },
            name: "search",
            open: true,
            fields: &[
                ("query", "string", true, "Terms to search for"),
                ("limit", "integer", false, "Defaults to 10"),
            ]
        )
    })
}
