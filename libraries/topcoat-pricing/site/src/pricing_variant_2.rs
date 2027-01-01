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
        plans: vec![("Team".into(), 4900, 49000), ("Agency".into(), 9900, 99000)],
    };
    Ok(view! { plan_picker(data: data, title: "Business plans") })
}
