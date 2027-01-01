use crate::components::settings_panel::settings_panel;
use crate::components::topcoat_settings::Preferences;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Preferences {
        name: "Research".into(),
        theme: "Light".into(),
        digest: false,
    };
    Ok(view! { settings_panel(data: data, title: "Quiet workspace") })
}
