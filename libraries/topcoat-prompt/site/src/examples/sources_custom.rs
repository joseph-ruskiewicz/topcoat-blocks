use crate::components::sources::sources_trigger;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="w-full max-w-lg">
            <details open=(true) class="group/sources rounded-lg border border-border p-3">
                sources_trigger(count: 2)
                <nav aria-label="References" class="mt-2 flex gap-3 text-sm underline">
                    <a href="https://doc.rust-lang.org/book/">"Rust Book"</a>
                    <a href="https://doc.rust-lang.org/std/">"Standard library"</a>
                </nav>
            </details>
        </div>
    })
}
