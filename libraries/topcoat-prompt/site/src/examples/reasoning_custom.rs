use crate::components::reasoning::reasoning_trigger;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="w-full max-w-lg">
            <details open=(true) class="group/reasoning rounded-lg border border-border p-3">
                reasoning_trigger(duration_secs: Some(3))
                <ul class="mt-2 list-inside list-disc text-sm">
                    <li>"Compared train times."</li>
                    <li>"Excluded connections under 15 minutes."</li>
                </ul>
            </details>
        </div>
    })
}
