use crate::components::checkpoint::checkpoint;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            checkpoint(id: "draft-1", title: "Original draft · expired", label: "Unavailable", disabled: true)
        </div>
    })
}
