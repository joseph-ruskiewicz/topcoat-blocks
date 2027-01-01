use super::button::{ButtonType, ButtonVariant, button};
use super::textarea::textarea;
use super::topcoat_comments::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn comment_thread(
    cx: &Cx,
    data: Thread,
    /// Heading for this instance.
    #[default("Discussion")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-comments">
            <div class="tools" data-closed=(data.resolved.to_string())>
                <strong>
                    (title)
                    " · "
                    (&data.anchor)
                </strong>
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { data-resolve="" },
                    "Resolve"
                )
            </div>
            <div class="posts" aria-live="polite">
                for c in data.comments() {
                    <div
                        data-id=(c.id.to_string())
                        data-parent=(c.parent.map(|v| v.to_string()).unwrap_or_default())
                    >
                        <b>(&c.author)</b>
                        <p>(&c.text)</p>
                    </div>
                }
            </div>
            <div class="compose">
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { data-cancel="" hidden=(true) }
                )
                textarea(
                    maxlength: 2000u32,
                    placeholder: "Write a comment or mention @someone",
                    attrs: attributes! { aria-label="Comment" }
                )
                <div>
                    <span role="status"></span>
                    button(
                        button_type: ButtonType::Button,
                        variant: ButtonVariant::Primary,
                        attrs: attributes! { class="primary" data-post="" },
                        "Post comment"
                    )
                </div>
            </div>
        </section>
        (child)
    })
}
