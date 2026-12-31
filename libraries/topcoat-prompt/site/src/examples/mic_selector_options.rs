use crate::components::mic_selector::mic_selector;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        mic_selector(
            name: "input",
            devices: &[
                ("built-in", "Laptop microphone"),
                ("usb", "USB studio mic"),
                ("headset", "Headset"),
            ],
            selected: "usb",
            attrs: attributes! { class="max-w-md" }
        )
    })
}
