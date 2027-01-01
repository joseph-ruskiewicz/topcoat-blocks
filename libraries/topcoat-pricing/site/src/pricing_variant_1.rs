use crate::components::plan_picker::plan_picker;
use crate::components::topcoat_pricing::Pricing;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Pricing {
        plans: vec![("Free".into(), 0, 0), ("Pro".into(), 1200, 12000)],
    };
    Ok(view! { plan_picker(data: data, title: "Individual plans") })
}
