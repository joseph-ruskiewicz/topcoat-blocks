use crate::components::account_settings::account_settings;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            account_settings(
                name: "Taylor Hill",
                email: "taylor@example.com",
                email_locked: true,
                schedules: &["Mentions", "All updates"]
            )
        },
    )
}
