use crate::components::comment_thread::comment_thread;
use crate::components::topcoat_comments::Thread;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = {
        let mut t = Thread::new("Navigation");
        let parent = t.post(None, "Sam", "Keep the shortcut?");
        t.post(parent, "Jo", "Yes, keep it visible.");
        t
    };
    Ok(view! { comment_thread(data: data, title: "Threaded replies") })
}
