use super::button::{ButtonType, ButtonVariant, button};
use super::input::{InputType, input};
use super::select::select;
use super::topcoat_inbox::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn message_inbox(
    cx: &Cx,
    data: Inbox,
    /// Heading for this instance.
    #[default("Messages")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-inbox">
            <div class="tools">
                <strong>(title)</strong>
                input(
                    input_type: InputType::Search,
                    placeholder: "Search inbox",
                    attrs: attributes! { aria-label="Search inbox" }
                )
                select(
                    attrs: attributes! { aria-label="Mailbox" },
                    <option>"Inbox"</option>
                    <option>"Unread"</option>
                    <option>"Archived"</option>
                )
                <output></output>
            </div>
            for (title, text, unread) in data.messages.iter() {
                inbox_message(title: title, text: text, unread: *unread)
            }
        </section>
        (child)
    })
}

/// Render one entry using the same markup as the full block.
#[component]
pub async fn inbox_message(cx: &Cx, title: &str, text: &str, unread: bool) -> Result<impl View> {
    Ok(view! {
        <article data-new=(unread.to_string())>
            button(
                button_type: ButtonType::Button,
                variant: ButtonVariant::Outline,
                attrs: attributes! { class="subject" },
                (title)
            )
            button(
                button_type: ButtonType::Button,
                variant: ButtonVariant::Outline,
                attrs: attributes! { class="archive" },
                "Archive"
            )
            <p hidden=(true)>(text)</p>
        </article>
    })
}
