use crate::components::message_inbox::message_inbox;
use crate::components::topcoat_inbox::Inbox;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Inbox {
        messages: vec![("Delivery".into(), "Your order arrived.".into(), false)],
    };
    Ok(view! { message_inbox(data: data, title: "Read messages") })
}
