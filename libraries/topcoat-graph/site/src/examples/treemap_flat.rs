use crate::components::{topcoat_graph::TreeNode, treemap::treemap};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        treemap(
            label: "Sessions by channel",
            nodes: vec![
                TreeNode::leaf("Web", 62.),
                TreeNode::leaf("App", 35.),
                TreeNode::leaf("Other", 12.).color("#9333ea"),
            ]
        )
    })
}
