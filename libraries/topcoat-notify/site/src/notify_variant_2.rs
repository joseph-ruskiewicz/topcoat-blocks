use crate::components::notification_center::notification_center;
use crate::components::topcoat_notify::Center;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Center::default();
    Ok(view! { notification_center(center: data, title: "All caught up") })
}
