use crate::components::notification_center::notification_center;
use crate::components::topcoat_notify::{Center, Kind, Notice};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = {
        let mut c = Center::default();
        c.push(Notice::new(
            "upload",
            "Upload failed",
            "Choose a smaller file.",
            Kind::Error,
        ))
        .unwrap();
        c
    };
    Ok(view! { notification_center(center: data, title: "Upload failed") })
}
