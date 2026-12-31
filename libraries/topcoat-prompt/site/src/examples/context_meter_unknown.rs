use crate::components::context_meter::context_meter;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { context_meter(used: 4370, limit: 0) })
}
