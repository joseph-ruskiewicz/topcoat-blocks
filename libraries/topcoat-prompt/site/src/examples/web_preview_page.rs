use crate::components::web_preview::web_preview;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        web_preview(
            attrs: attributes! { class="max-w-xl" },
            title: "Studio",
            html: "<style>body{background:#ecfdf5;color:#064e3b}</style><h2>North Studio</h2><p>Design for independent teams.</p>"
        )
    })
}
