use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

use crate::components::reasoning::{reasoning, reasoning_content};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        reasoning(
            duration_secs: Some(12),
            open: true,
            reasoning_content(
                "Three nights in Lisbon and two in Porto fits the dates. The train between \
                them is faster than flying once you count the airports."
            )
        )
    })
}
