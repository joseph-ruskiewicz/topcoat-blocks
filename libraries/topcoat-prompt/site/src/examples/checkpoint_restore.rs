use crate::components::checkpoint::checkpoint;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view, attributes},
    runtime::{Event, signal},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let restored = signal(cx, || false);
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            checkpoint(
                id: "draft-2", title: "Before shortening the introduction",
                button_attrs: attributes! { @click=$(|_e: Event| restored.set(true)) }
            )
            <div :hidden=$(restored.get())>
                <p class="text-sm">"The trail opens in May."</p>
            </div>
            <div :hidden=$(!restored.get())>
                <p class="text-sm">"The coastal trail opens in May, when the wildflowers are in bloom."</p>
                <button type="button" class="mt-2 text-sm underline" @click=$(|_e: Event| restored.set(false))>"Undo restore"</button>
            </div>
        </div>
    })
}
