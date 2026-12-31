use crate::components::mic_selector::mic_selector;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { mic_selector(request_access: true) })
}
