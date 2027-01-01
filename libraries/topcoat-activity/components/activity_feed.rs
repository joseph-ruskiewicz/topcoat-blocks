use super::button::{ButtonType, ButtonVariant, button};
use super::select::select;
use super::topcoat_activity::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn activity_feed(
    cx: &Cx,
    data: Feed,
    /// Heading for this instance.
    #[default("Activity")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-activity">
            <div class="tools">
                <strong>(title)</strong>
                select(
                    attrs: attributes! { aria-label="Person" },
                    <option value="">"Everyone"</option>
                )
                select(
                    attrs: attributes! { aria-label="Action" },
                    <option value="">"All actions"</option>
                )
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { data-export="" },
                    "Save JSON"
                )
            </div>
            <div class="events">
                for e in data.events() {
                    <div
                        data-id=(&e.id)
                        data-time=(e.time.to_string())
                        data-actor=(&e.actor)
                        data-action=(e.action.label())
                    >
                        (&e.target)
                    </div>
                }
            </div>
            <output></output>
        </section>
        (child)
    })
}
