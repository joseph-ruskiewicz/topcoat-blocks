use crate::components::histogram::histogram;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { histogram(label: "Wait time in minutes", samples: vec![]) })
}
