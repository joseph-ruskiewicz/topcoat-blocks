use crate::components::{sunburst_chart::sunburst_chart, topcoat_graph::TreeNode};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        sunburst_chart(
            label: "Sessions by channel",
            nodes: vec![
                TreeNode::leaf("Web", 62.),
                TreeNode::leaf("App", 35.),
                TreeNode::leaf("Other", 12.).color("#9333ea"),
            ]
        )
    })
}
