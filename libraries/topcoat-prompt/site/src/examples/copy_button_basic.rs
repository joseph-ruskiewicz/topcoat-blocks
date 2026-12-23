use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

// Install both with `topcoat-blocks add input copy_button`.
use crate::components::{copy_button::copy_button, input::input};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let invite = "https://example.com/invite/7Q2-KD9";

    Ok(view! {
        <div class="relative w-full max-w-md">
            input(attrs: attributes! {
                aria-label="Invite link" readonly=(true) value=(invite) class="pr-11"
            })
            <span class="absolute inset-y-0 right-0 flex items-center">
                copy_button(text: invite, label: "Copy invite link")
            </span>
        </div>
    })
}
