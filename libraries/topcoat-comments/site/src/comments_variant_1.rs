use crate::components::comment_thread::comment_thread;
use crate::components::topcoat_comments::Thread;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Thread::new("Homepage headline");
    Ok(view! { comment_thread(data: data, title: "New discussion") })
}
