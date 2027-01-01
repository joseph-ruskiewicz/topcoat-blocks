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
                name: "Alex Park",
                email: "alex@example.com",
                schedules: &["Weekly digest", "Daily", "Off"]
            )
        },
    )
}
