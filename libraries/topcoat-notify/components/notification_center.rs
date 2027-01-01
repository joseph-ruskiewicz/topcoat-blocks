use super::button::{ButtonType, ButtonVariant, button};
use super::topcoat_notify::Center;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn notification_center(
    cx: &Cx,
    center: Center,
    /// Heading for this instance.
    #[default("Inbox")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tn" aria-label="Notifications">
            <div class="tn-head">
                <h2>
                    (title)
                    " "
                    <span>(center.unread())</span>
                </h2>
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    "Mark all as read"
                )
            </div>
            <div class="tn-tabs">
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { aria-pressed="true" },
                    "All"
                )
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { aria-pressed="false" },
                    "Unread"
                )
            </div>
            <div class="tn-items">
                for n in center.items() {
                    <div
                        data-id=(&n.id)
                        data-kind=(n.kind.as_str())
                        data-read=(n.read.to_string())
                    >
                        button(
                            button_type: ButtonType::Button,
                            variant: ButtonVariant::Outline,
                            <strong>(&n.title)</strong>
                            <span>(&n.message)</span>
                        )
                        button(
                            button_type: ButtonType::Button,
                            variant: ButtonVariant::Outline,
                            attrs: attributes! { aria-label="Dismiss" },
                            "×"
                        )
                    </div>
                }
            </div>
            <p hidden=(true)>"You're all caught up."</p>
            <div class="tn-toasts" aria-live="polite" aria-relevant="additions text"></div>
        </section>
        (child)
    })
}
