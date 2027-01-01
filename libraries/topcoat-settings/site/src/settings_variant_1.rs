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
        name: "Night studio".into(),
        theme: "Dark".into(),
        digest: true,
    };
    Ok(view! { settings_panel(data: data, title: "Dark theme") })
}
