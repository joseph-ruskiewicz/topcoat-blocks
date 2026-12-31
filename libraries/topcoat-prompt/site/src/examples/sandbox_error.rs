use crate::components::sandbox::sandbox;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        sandbox(
            title: "Report",
            error: "Missing variable: total",
            html: "<p>{{total}}</p>",
            show_source: true,
            logs: "Stopped at line 1"
        )
    })
}
