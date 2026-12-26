use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

use crate::components::sources::{source, sources, sources_content};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        sources(
            count: 2,
            open: true,
            sources_content(
                source(href: "https://www.rust-lang.org/learn", title: "Learn Rust")
                source(
                    href: "https://doc.rust-lang.org/std/",
                    title: "The standard library"
                )
            )
        )
    })
}
