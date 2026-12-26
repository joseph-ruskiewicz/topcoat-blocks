use crate::components::model_selector::{effort_selector, model_selector};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view, attributes},
    runtime::{Event, signal},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let model = signal(cx, || "Compact".to_owned());
    let effort = signal(cx, || "Low".to_owned());
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            <div class="flex flex-wrap gap-2">
                model_selector(name: "model", attrs: attributes! { @change=$(|e: Event| model.set(e.target.value)) },
                    <option>"Compact"</option><option>"Advanced"</option>
                )
                effort_selector(label: "Effort", name: "effort", disabled: false, attrs: attributes! { @change=$(|e: Event| effort.set(e.target.value)) },
                    <option>"Low"</option><option>"Medium"</option><option>"High"</option>
                )
            </div>
            <div class="text-sm" aria-live="polite">
                <output :value=$(model.get())></output>" · "<output :value=$(effort.get())></output>
            </div>
        </div>
    })
}
