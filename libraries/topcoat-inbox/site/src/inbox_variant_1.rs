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
        messages: vec![
            (
                "Review proposal".into(),
                "Can you check the budget?".into(),
                true,
            ),
            ("New client".into(), "Schedule a kickoff.".into(), true),
        ],
    };
    Ok(view! { message_inbox(data: data, title: "Unread requests") })
}
